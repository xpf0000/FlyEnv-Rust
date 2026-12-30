// WindowsActionPipe.ts · FlyEnv c39c72df, adapted for the native runner.
using System;
using System.IO;
using System.IO.Pipes;
using System.Text;
using System.Diagnostics;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Security.AccessControl;
using Microsoft.Win32.SafeHandles;
// Only launch diagnostics are returned here. Business results still require native pipe authentication.
public sealed class FlyEnvActionLaunch {
  public string phase = "launch";
  public bool childStarted;
  public int? nativeErrorCode;
  public string exceptionType;
  public bool pipeConnectFailed;
  public string message;
  public int code = 1;
}
public static class FlyEnvActionPipe {
  // Run Process.Start/WaitForExit outside the PowerShell runspace so it can serve the pipe
  // while consent is pending and while the client is waiting for its private action payload.
  // Reusing the already started broker removes a second ordinary PowerShell startup.
  // LongRunning gives blocking consent/exit waits a dedicated background thread; small
  // enterprise VMs must not wait for the thread pool to grow behind the stdin watcher.
  public static System.Threading.Tasks.Task<FlyEnvActionLaunch> Launch(string executable, string arguments, bool elevated) {
    return System.Threading.Tasks.Task.Factory.StartNew(delegate {
      var result = new FlyEnvActionLaunch(); Process process = null;
      try {
        var info = new ProcessStartInfo(executable, arguments);
        info.UseShellExecute = elevated;
        info.CreateNoWindow = true;
        info.WindowStyle = ProcessWindowStyle.Hidden;
        if (elevated) info.Verb = "runas";
        else {
          // An ordinary child must not inherit broker stdin or write into its authenticated
          // result/launch protocol. Its own stdout/stderr are drained and never trusted.
          info.RedirectStandardInput = true;
          info.RedirectStandardOutput = true;
          info.RedirectStandardError = true;
        }
        process = Process.Start(info);
        // Record the potentially started state immediately, before any diagnostic/handle check.
        result.childStarted = true; result.phase = "wait";
        // Start may succeed without returning a usable handle; that is potentially executed.
        if (process == null) throw new InvalidOperationException("Windows did not return an action process handle");
        if (!elevated) {
          process.StandardInput.Close();
          // CopyToAsync discards chunks without accumulating attacker-controlled output lines.
          process.StandardOutput.BaseStream.CopyToAsync(Stream.Null);
          process.StandardError.BaseStream.CopyToAsync(Stream.Null);
        }
        process.WaitForExit(); result.code = process.ExitCode;
        if (result.code == 73) {
          result.nativeErrorCode = 73; result.pipeConnectFailed = true;
          result.message = "The action process could not connect to the FlyEnv result pipe";
        }
      } catch (Exception error) {
        while (error.InnerException != null) error = error.InnerException;
        var native = error as Win32Exception;
        if (native != null) result.nativeErrorCode = native.NativeErrorCode;
        result.exceptionType = error.GetType().FullName; result.message = error.Message;
      } finally { if (process != null) process.Dispose(); }
      return result;
    }, System.Threading.Tasks.TaskCreationOptions.LongRunning);
  }
  // The anonymous stdin handle belongs to Rust. Its EOF means the actual parent died or closed.
  // Exit closes the native pipe even if Rust was terminated before its grace-period timer ran.
  // Continue using the bootstrap's exact reader: it may already buffer bytes past the JSON frame.
  // Opening Console.In here would create a competing consumer and could hide a buffered EOF/data.
  public static void WatchParent(TextReader input) {
    System.Threading.Tasks.Task.Factory.StartNew(delegate {
      try { while (input.ReadLine()!=null) {} } catch {} finally { Environment.Exit(0); }
    }, System.Threading.Tasks.TaskCreationOptions.LongRunning);
  }
  [StructLayout(LayoutKind.Sequential)] struct SA { public int size; public IntPtr descriptor; public int inherit; }
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
  static extern SafePipeHandle CreateNamedPipe(string name, uint mode, uint type, uint instances, uint output, uint input, uint timeout, ref SA sa);
  [DllImport("kernel32.dll", SetLastError=true)] static extern bool GetNamedPipeClientProcessId(SafePipeHandle pipe, out uint pid);
  [DllImport("kernel32.dll", SetLastError=true)] static extern bool ProcessIdToSessionId(uint pid, out uint session);
  [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool QueryFullProcessImageName(IntPtr process, int flags, StringBuilder path, ref int size);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
  [DllImport("advapi32.dll", SetLastError=true)] static extern bool GetTokenInformation(IntPtr token, int kind, out int value, int size, out int returned);

  // Original SID gets read/write without FILE_CREATE_PIPE_INSTANCE; BA/SYSTEM are trusted administrators.
  // FIRST_PIPE_INSTANCE refuses a squatted name, and REJECT_REMOTE_CLIENTS limits this pipe to this device.
  public static NamedPipeServerStream Create(string name, string sid) {
    var acl = new RawSecurityDescriptor("D:P(A;;0x12019b;;;" + sid + ")(A;;GA;;;BA)(A;;GA;;;SY)");
    var bytes = new byte[acl.BinaryLength]; acl.GetBinaryForm(bytes, 0);
    IntPtr descriptor = Marshal.AllocHGlobal(bytes.Length);
    try {
      Marshal.Copy(bytes, 0, descriptor, bytes.Length);
      var sa = new SA { size=Marshal.SizeOf(typeof(SA)), descriptor=descriptor, inherit=0 };
      var handle = CreateNamedPipe("\\\\.\\pipe\\" + name, 0x40080003, 8, 1, 65536, 65536, 0, ref sa);
      if (handle.IsInvalid) { int error=Marshal.GetLastWin32Error(); handle.Dispose(); throw new Win32Exception(error); }
      try { return new NamedPipeServerStream(PipeDirection.InOut, true, false, handle); }
      catch { handle.Dispose(); throw; }
    } finally { Marshal.FreeHGlobal(descriptor); }
  }

  // Read a bounded UTF-8 frame before impersonating: Windows uses the token associated with the last read.
  // A peer that stalls is disconnected after a bounded interval; it cannot hold the channel indefinitely.
  public static string ReadLine(NamedPipeServerStream pipe, int maxBytes, int timeout) {
    using (var data = new MemoryStream()) {
      var bytes = new byte[4096]; var deadline=DateTime.UtcNow.AddMilliseconds(timeout);
      while (true) {
        if (DateTime.UtcNow>=deadline) throw new TimeoutException("Pipe peer timed out");
        int left=(int)Math.Max(1, (deadline-DateTime.UtcNow).TotalMilliseconds);
        var pending=pipe.ReadAsync(bytes, 0, bytes.Length);
        if (!pending.Wait(left)) throw new TimeoutException("Pipe peer timed out");
        int count=pending.Result;
        if (count==0) throw new EndOfStreamException();
        int end=Array.IndexOf(bytes, (byte)10, 0, count); int length=end<0 ? count : end;
        if (data.Length+length>maxBytes) throw new InvalidDataException("Pipe result exceeds its limit");
        data.Write(bytes, 0, length);
        if (end>=0) return new UTF8Encoding(false, true).GetString(data.ToArray()).TrimEnd((char)13);
      }
    }
  }

  // Compare actual native PID, session and image; never trust fields claimed in a JSON response.
  // The identification token must be elevated for privileged actions, including alternate-account UAC.
  public static bool Authenticate(NamedPipeServerStream pipe, string sid, bool elevated, string executable) {
    uint pid, session, ownSession;
    if (!GetNamedPipeClientProcessId(pipe.SafePipeHandle, out pid) ||
        !ProcessIdToSessionId(pid, out session) || !ProcessIdToSessionId((uint)Process.GetCurrentProcess().Id, out ownSession) || session!=ownSession) return false;
    IntPtr process=OpenProcess(0x1000, false, pid);
    if (process==IntPtr.Zero) return false;
    try {
      var path=new StringBuilder(32768); int size=path.Capacity;
      if (!QueryFullProcessImageName(process, 0, path, ref size) || !String.Equals(path.ToString(), executable, StringComparison.OrdinalIgnoreCase)) return false;
    } finally { CloseHandle(process); }
    bool accepted=false;
    pipe.RunAsClient(delegate {
      using (var identity=WindowsIdentity.GetCurrent(true)) {
        if (identity==null) return;
        if (!elevated) { accepted=identity.User.Value==sid; return; }
        int value, returned;
        accepted=GetTokenInformation(identity.Token, 20, out value, 4, out returned) && value!=0 &&
          new WindowsPrincipal(identity).IsInRole(WindowsBuiltInRole.Administrator);
      }
    });
    return accepted;
  }
}
