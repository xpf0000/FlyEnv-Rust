// Template text from compose-build/Form. The host writes these only on save.
export function apacheVhost(root: string, phpPort: string) {
  return `<VirtualHost *:80>
    ServerAdmin webmaster@example.com
    DocumentRoot "${root}"
    ServerName localhost

    # File Access Restrictions
    <Files ~ (\\.user.ini|\\.htaccess|\\.git|\\.svn|\\.project|LICENSE|README.md)$>
        Require all denied
    </Files>

    # PHP
    <FilesMatch \\.php$>
        SetHandler "proxy:fcgi://php:${phpPort}"
    </FilesMatch>

    # Directory
    <Directory "${root}">
        SetOutputFilter DEFLATE
        Options FollowSymLinks
        AllowOverride All
        Require all granted
        DirectoryIndex index.php index.html index.htm default.php default.html default.htm
    </Directory>
</VirtualHost>
`
}

export function nginxVhost(rootPath: string, phpPort: string) {
  return `server {
    listen 80;
    server_name localhost;

    root ${rootPath};
    index index.php index.html index.htm;

    location / {
        try_files $uri $uri/ /index.php?$query_string;
    }

    location ~ \\.php$ {
        fastcgi_pass   php:${phpPort};
        fastcgi_index  index.php;
        include fastcgi_params;
        fastcgi_split_path_info ^(.+?\\.php)(/.*)$;
        fastcgi_param  SCRIPT_FILENAME  $document_root$fastcgi_script_name;
        fastcgi_param  PATH_INFO        $fastcgi_path_info;
    }

    location ~ /\\.(?!well-known).* {
        deny all;
    }

    location ~ ^/(\\.user.ini|\\.htaccess|\\.git|\\.svn|\\.project|LICENSE|README.md) {
        return 404;
    }

    location ~* \\.(gif|jpg|jpeg|png|bmp|swf)$ {
        expires 30d;
        access_log off;
    }

    location ~* \\.(js|css)$ {
        expires 12h;
        access_log off;
    }
}`
}

export function caddyConfig(docRoot: string, phpPort: string | undefined) {
  let caddyfileContent = `http://localhost:80 {\n`
  caddyfileContent += `    root * /srv`

  if (docRoot !== "/") {
    caddyfileContent += `/${docRoot}`
  }

  caddyfileContent += "\n"

  if (phpPort) {
    caddyfileContent += `    file_server
    route {
        try_files {path} {path}/ /index.php?{query}
        php_fastcgi php:${phpPort}
    }
    @forbidden {
        path *.user.ini *.htaccess *.git *.svn *.project LICENSE README.md
    }
    respond @forbidden 403
}`
  } else {
    caddyfileContent += `    file_server\n}\n`
  }

  return caddyfileContent
}
