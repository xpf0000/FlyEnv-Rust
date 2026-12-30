// Hosts, selected PHP installations and private Tomcat files have distinct
// path and content policies. Request data is delivered only after the
// elevated process has been authenticated by the original account.
using System;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;
using System.Security.Cryptography;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

public static class FlyEnvWindowsHosts {
    const int Limit = 1024 * 1024;
    [StructLayout(LayoutKind.Sequential)]
    struct Info {
        public uint Attributes;
        public System.Runtime.InteropServices.ComTypes.FILETIME Created, Accessed, Written;
        public uint Volume, HighSize, LowSize, Links, HighIndex, LowIndex;
    }
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool GetFileInformationByHandle(SafeFileHandle handle, out Info info);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern uint GetFinalPathNameByHandle(SafeFileHandle handle, StringBuilder path, uint size, uint options);

    [DllImport("kernel32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
    static extern SafeFileHandle CreateFile(string name, uint access, uint share, IntPtr security,
        uint disposition, uint flags, IntPtr template);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool SetFileInformationByHandle(SafeFileHandle file, int kind, byte[] info, uint size);

    static void Store(FileStream file, byte[] data) {
        file.Position=0;
        file.Write(data,0,data.Length);
        file.SetLength(data.Length);
        file.Flush(true);
    }
    static void Validate(byte[] bytes,bool hosts) {
        if (!hosts) {
            if (bytes.Length>Limit) throw new IOException("Invalid PHP document size");
            return;
        }
        if (bytes.Length>Limit || Array.IndexOf(bytes,(byte)0)>=0) throw new IOException("Invalid hosts content");
        new UTF8Encoding(false,true).GetCharCount(bytes);
    }
    public static string Execute(string method,string expected,string data) {
        bool write = method == "writeFileByRoot";
        if (!write && (method!="readFileByRoot" || expected!="hosts-v1" || !String.IsNullOrEmpty(data)))
            throw new IOException("Invalid hosts operation");
        string system = Environment.SystemDirectory;
        string target = Path.Combine(system,@"drivers\etc\hosts");
        return Checked(target,write,expected,data,true);
    }
    // The default template is read-only. The error log may only be emptied.
    static bool SafeParts(string[] parts) {
        foreach (string part in parts) {
            if (part.Length==0 || part.EndsWith(" ") || part.EndsWith(".") ||
                part.IndexOfAny(new char[]{'/','\0',':','*','?','"','<','>','|'})>=0) return false;
            foreach(char c in part) if(Char.IsControl(c))return false;
            string stem=part.Split('.')[0].TrimEnd().ToUpperInvariant();
            if(stem=="CON" || stem=="PRN" || stem=="AUX" || stem=="NUL" ||
                (stem.Length==4 && (stem.StartsWith("LPT") || stem.StartsWith("COM")) &&
                 "0123456789¹²³".IndexOf(stem[3])>=0))return false;
        }
        return true;
    }
    static bool CatalinaDate(string value) {
        DateTime date;
        return DateTime.TryParseExact(value,"yyyy-MM-dd",System.Globalization.CultureInfo.InvariantCulture,
            System.Globalization.DateTimeStyles.None,out date);
    }
    public static bool TomcatDocument(string relative,string role,bool write) {
        if(String.IsNullOrEmpty(relative))return false;
        string[] parts=relative.Split('\\');
        if(!SafeParts(parts))return false;
        if(role=="tomcat-site-log") {
            if(parts.Length!=3 || parts[0]!="site-logs" || !Regex.IsMatch(parts[1],@"^[0-9]+$"))return false;
            var match=Regex.Match(parts[2],@"^([a-zA-Z0-9.-]+)-tomcat_access_log(?:\.([0-9]{4}-[0-9]{2}-[0-9]{2}))?\.log$");
            string host=match.Groups[1].Value;
            return match.Success && !host.StartsWith(".") && !host.EndsWith(".") && !host.Contains("..") &&
                (!match.Groups[2].Success || CatalinaDate(match.Groups[2].Value));
        }
        if(parts.Length!=4 || parts[0]!="profiles" || !Regex.IsMatch(parts[1],@"^tomcat[0-9]+$"))return false;
        string name=parts[3];
        if(role=="tomcat-console")
            return parts[2]=="logs" && name.Length==23 && name.StartsWith("catalina.",StringComparison.Ordinal)
                && name.EndsWith(".log",StringComparison.Ordinal) && CatalinaDate(name.Substring(9,10));
        if(parts[2]!="conf")return false;
        if(role=="tomcat-default")return !write && (name=="server.xml.default" || name=="web.xml.default");
        return role=="tomcat-xml" && (name=="server.xml" || name=="web.xml");
    }
    public static string ExecuteTomcat(string local,string target,string role,string method,string expected,string data) {
        bool write=method=="writeFileByRoot";
        if(!write && (method!="readFileByRoot" || expected!="tomcat-v1" || !String.IsNullOrEmpty(data)) ||
           role!="tomcat-xml" && !String.IsNullOrEmpty(data))throw new IOException("Invalid Tomcat operation");
        if(String.IsNullOrEmpty(local) || local.StartsWith(@"\\") || !Path.IsPathRooted(local))
            throw new IOException("Missing data directory");
        string root=Path.Combine(local,@"FlyEnv-Native-PoC\tomcat\");
        if(String.IsNullOrEmpty(target) || !target.StartsWith(root,StringComparison.OrdinalIgnoreCase) ||
           !TomcatDocument(target.Substring(root.Length),role,write) || Path.GetFullPath(target)!=target)
            throw new IOException("Invalid Tomcat document");
        return Checked(target,write,expected,data,false);
    }

    public static bool PhpDocument(string relative,string role,bool write) {
        if (String.IsNullOrEmpty(relative)) return false;
        string[] parts=relative.Split('\\');
        if(parts.Length<2 || !SafeParts(parts))return false;
        int n=parts.Length;
        string name=parts[n-1];
        if(role=="php-ini")return name=="php.ini";
        if(role=="php-default")return !write && name=="php.ini.default";
        return role=="php-error" && n>=4 && parts[n-3]=="var" && parts[n-2]=="log" &&
            name.Length>4 && name.EndsWith(".log",StringComparison.OrdinalIgnoreCase);
    }

    public static bool PhpInstalled(string dir) {
        foreach (string folder in new string[]{dir,Path.Combine(dir,"bin"),Path.Combine(dir,"sbin")}) {
            if (!Directory.Exists(folder) || (File.GetAttributes(folder)&FileAttributes.ReparsePoint)!=0)
                continue;
            string file=Path.Combine(folder,"php-cgi.exe");
            if (File.Exists(file) && (File.GetAttributes(file)&
                (FileAttributes.Directory | FileAttributes.ReparsePoint))==0) return true;
        }
        return false;
    }

    public static bool SelectedCgi(string dir,string relative) {
        if(String.IsNullOrEmpty(relative))return false;
        string[] parts=relative.Split('\\');
        if (!String.Equals(parts[parts.Length-1],"php-cgi.exe",StringComparison.OrdinalIgnoreCase) ||
            (parts.Length>1 && parts[0]!="bin" && parts[0]!="sbin")) return false;
        string baseDir=dir;
        for(int i=0;i<parts.Length-1;i++) {
            if ((i>0 && (parts[i]=="bin" || parts[i]=="sbin")) ||
                !PhpDocument(parts[i]+@"\php.ini","php-ini",false))return false;
            baseDir=Path.Combine(baseDir,parts[i]);
            if (!Directory.Exists(baseDir) ||
                (File.GetAttributes(baseDir)&FileAttributes.ReparsePoint)!=0)return false;
        }
        string path=Path.Combine(baseDir,parts[parts.Length-1]);
        return File.Exists(path) &&
            (File.GetAttributes(path)&(FileAttributes.Directory|FileAttributes.ReparsePoint))==0;
    }

    public static string ExecutePhp(string local,string target,string role,string method,string expected,string data,string launcher) {
        bool write=method=="writeFileByRoot";
        if(!write && (method!="readFileByRoot" || expected!="php-v1" || !String.IsNullOrEmpty(data)) ||
           role=="php-error" && !String.IsNullOrEmpty(data))throw new IOException("Invalid PHP operation");
        if(String.IsNullOrEmpty(local) || local.StartsWith(@"\\") || !Path.IsPathRooted(local))
            throw new IOException("Missing data directory");
        string root=Path.Combine(local,@"FlyEnv-Native-PoC\app\");
        if(String.IsNullOrEmpty(target) || !target.StartsWith(root,StringComparison.OrdinalIgnoreCase) ||
           !PhpDocument(target.Substring(root.Length),role,write) || Path.GetFullPath(target)!=target)
            throw new IOException("Invalid PHP document path");
        string dir=Path.GetDirectoryName(target);
        if(role=="php-error")dir=Path.GetDirectoryName(Path.GetDirectoryName(dir));
        if(String.IsNullOrEmpty(launcher) ? !PhpInstalled(dir) : !SelectedCgi(dir,launcher))
            throw new IOException("Invalid PHP installation");
        return Checked(target,write,expected,data,false);
    }
    public static bool PickedDocument(string relative,string role,bool image) {
        if(String.IsNullOrEmpty(relative))return false;
        string[] parts=relative.Split('\\');
        if(!SafeParts(parts))return false;
        if(!image)return role=="selected-text";
        if(role!="selected-image" || String.Equals(parts[0],"tools",StringComparison.OrdinalIgnoreCase))return false;
        switch(Path.GetExtension(relative).ToLowerInvariant()) {
            case ".jpeg":case ".jpg":case ".png":case ".tiff":
            case ".webp":case ".gif":case ".heif":case ".avif":return true;
            default:return false;
        }
    }
    public static bool PreviewHeader(string path,byte[] bytes) {
        if(bytes==null || bytes.Length<12 || bytes.Length>6*Limit)return false;
        string header=Encoding.ASCII.GetString(bytes,0,12);
        switch(Path.GetExtension(path).ToLowerInvariant()) {
            case ".jpg":case ".jpeg":return bytes[0]==255 && bytes[1]==216 && bytes[2]==255;
            case ".png":return bytes[0]==137 && header.Substring(1,7)=="PNG\r\n\x1a\n";
            case ".gif":return header.Substring(0,6)=="GIF87a" || header.Substring(0,6)=="GIF89a";
            case ".tiff":return header.Substring(0,4)=="II*\0" || header.Substring(0,4)=="MM\0*";
            case ".webp":return header.Substring(0,4)=="RIFF" && header.Substring(8)=="WEBP";
            case ".avif":return header.Substring(4)=="ftypavif" || header.Substring(4)=="ftypavis";
            case ".heif":return header.Substring(4)=="ftypheic" || header.Substring(4)=="ftypheix" ||
                header.Substring(4)=="ftypmif1" || header.Substring(4)=="ftypmsf1";
            default:return false;
        }
    }
    static void CheckParents(string directory) {
        for (string name=directory; !String.IsNullOrEmpty(name); name=Path.GetDirectoryName(name))
            if ((File.GetAttributes(name)&FileAttributes.ReparsePoint)!=0)
                throw new IOException("Redirected Windows directory");
    }
    public static string ExecutePicked(string local,string target,string role,string method,string expected,string data) {
        bool image=method=="writeBufferBase64ByRoot";
        if(!image && (method!="readFileByRoot" || !String.IsNullOrEmpty(data)))
            throw new IOException("Invalid import operation");
        if(String.IsNullOrEmpty(local) || local.StartsWith(@"\\") || !Path.IsPathRooted(local))
            throw new IOException("Missing data directory");
        string root=Path.Combine(local,@"FlyEnv-Native-PoC\");
        if(String.IsNullOrEmpty(target) || !target.StartsWith(root,StringComparison.OrdinalIgnoreCase) ||
            Path.GetFullPath(target)!=target || !PickedDocument(target.Substring(root.Length),role,image))
            throw new IOException("Invalid selected file");
        string directory=Path.GetDirectoryName(target);
        CheckParents(directory);
        if(image) {
            byte[] bytes=Convert.FromBase64String(data);
            if(!PreviewHeader(target,bytes) || data!=Convert.ToBase64String(bytes))
                throw new IOException("Invalid image preview");
            if(expected!=null && expected.StartsWith("create.",StringComparison.Ordinal))
                return PublishPreview(target,directory,expected,bytes);
        }
        return Checked(target,image,expected,data,false,true);
    }

    // FILE_RENAME_INFO with no replacement, null RootDirectory and a
    // nul-terminated absolute path. The byte count excludes the terminator.
    public static byte[] PreviewRenameInfo(string target) {
        byte[] name=Encoding.Unicode.GetBytes(target);
        int offset=2*IntPtr.Size;
        byte[] buffer=new byte[offset+4+name.Length+2];
        Buffer.BlockCopy(BitConverter.GetBytes(name.Length),0,buffer,offset,4);
        Buffer.BlockCopy(name,0,buffer,offset+4,name.Length);
        return buffer;
    }
    static void VerifyPreviewHandle(SafeFileHandle handle,string target,string parentStamp) {
        Info info;
        var path=new StringBuilder(32768);
        bool directory=parentStamp!=null;
        if(handle.IsInvalid || !GetFileInformationByHandle(handle,out info) ||
            (info.Attributes&0x410)!=(directory?0x10:0) || (!directory && info.Links!=1) ||
            GetFinalPathNameByHandle(handle,path,(uint)path.Capacity,0)==0 ||
            !String.Equals(path.ToString(),@"\\?\"+target,StringComparison.OrdinalIgnoreCase))
            throw new IOException("Redirected preview destination");
        if(directory && parentStamp!="create."+info.Volume.ToString("x8")+info.HighIndex.ToString("x8")+info.LowIndex.ToString("x8"))
            throw new IOException("Selected directory changed");
    }
    static string PublishPreview(string target,string directory,string expected,byte[] bytes) {
        // Deny directory deletion until publication. The file handle is
        // exclusive, including through the rename or failed-write cleanup.
        using(var parent=CreateFile(directory,0x80,3,IntPtr.Zero,3,0x02200000,IntPtr.Zero)) {
            VerifyPreviewHandle(parent,directory,expected);
            string tmp=Path.Combine(directory,".flyenv-preview-"+Guid.NewGuid().ToString("N"));
            using(var handle=CreateFile(tmp,0xC0010000,0,IntPtr.Zero,1,0x00200000,IntPtr.Zero)) {
                if(handle.IsInvalid)throw new IOException("Cannot create image preview");
                using(var file=new FileStream(handle,FileAccess.ReadWrite)) {
                    bool published=false;
                    try {
                        VerifyPreviewHandle(handle,tmp,null);
                        Store(file,bytes);
                        CheckParents(directory);
                        VerifyPreviewHandle(parent,directory,expected);
                        VerifyPreviewHandle(handle,tmp,null);
                        byte[] info=PreviewRenameInfo(target);
                        if(!SetFileInformationByHandle(handle,3,info,(uint)info.Length))
                            throw new IOException("Cannot publish image preview");
                        published=true;
                        return "changed";
                    } finally {
                        if(!published)SetFileInformationByHandle(handle,4,BitConverter.GetBytes(1),4);
                    }
                }
            }
        }
    }
    static string Checked(string target,bool write,string expected,string data,bool hosts,bool picked=false) {
        for (string name=target; !String.IsNullOrEmpty(name); name=Path.GetDirectoryName(name))
            if ((File.GetAttributes(name)&FileAttributes.ReparsePoint)!=0)
                throw new IOException("Redirected Windows file path");
        using (var file=new FileStream(target,FileMode.Open,write?FileAccess.ReadWrite:FileAccess.Read,FileShare.Read)) {
            Info info;
            var path=new StringBuilder(32768);
            if (!GetFileInformationByHandle(file.SafeFileHandle,out info) || info.Links!=1 ||
                (info.Attributes&0x410)!=0 || file.Length>(picked ? (write ? 6 : 5)*Limit : Limit) ||
                GetFinalPathNameByHandle(file.SafeFileHandle,path,(uint)path.Capacity,0)==0 ||
                !String.Equals(path.ToString(),@"\\?\"+target,StringComparison.OrdinalIgnoreCase))
                throw new IOException("Invalid Windows file identity");
            string id = info.Volume.ToString("x8")+info.HighIndex.ToString("x8")+info.LowIndex.ToString("x8");
            if(picked) {
                string version=id+"."+info.Written.dwHighDateTime.ToString("x8")+info.Written.dwLowDateTime.ToString("x8")+file.Length.ToString("x16");
                if(version!=expected)throw new IOException("Selected file changed");
            }
            byte[] before=new byte[(int)file.Length];
            for (int pos=0;pos<before.Length;) {
                int n=file.Read(before,pos,before.Length-pos);
                if(n<=0)throw new IOException("Incomplete Windows file snapshot");
                pos+=n;
            }
            if(!picked)Validate(before,hosts);
            if (!write) return id+"."+Convert.ToBase64String(before);
            if(!picked)using(var hash=SHA256.Create()) {
                var digest=BitConverter.ToString(hash.ComputeHash(before)).Replace("-","").ToLowerInvariant();
                if (id+"."+digest!=expected) throw new IOException("Windows file changed since preview");
            }
            var next=Convert.FromBase64String(data);
            if(!picked)Validate(next,hosts);
            if (data==Convert.ToBase64String(before))return "unchanged";
            try { Store(file,next); } catch { Store(file,before);throw; }
            return "changed";
        }
    }
}
