//! Verbatim templates from FlyEnv c39c72df, static/tmpl/macOS and static/tmpl.
//! tests/parity/verify-original-site-vhosts.mjs checks all eight against the checkout.
use super::Engine;

impl Engine {
    pub(crate) fn default_template(self, ssl: bool) -> &'static str {
        match (self, ssl) {
            (Self::Nginx, false) => {
                r###"server
{
    listen #Port_Nginx#;
    server_name #Server_Alias#;
    index index.php index.html index.htm default.php default.htm default.html;
    root "#Server_Root#";

    #PHP-INFO-START
    include enable-php.conf;
    #PHP-INFO-END

    #REWRITE-START URL rewrite rule reference, modifying this will invalidate the pseudo-static rules set in the panel
    include "#Rewrite_Path#/#Server_Name#.conf";
    #REWRITE-END

    #Files or directories forbidden from access
    location ~ ^/(\.user.ini|\.htaccess|\.git|\.svn|\.project|LICENSE|README.md)
    {
        return 404;
    }

    #Settings related to the directory for one-click SSL certificate verification
    location ~ \.well-known{
        allow all;
    }

    location ~ .*\.(gif|jpg|jpeg|png|bmp|swf)$
    {
        expires      30d;
        error_log off;
        access_log /dev/null;
    }

    location ~ .*\.(js|css)?$
    {
        expires      12h;
        error_log off;
        access_log /dev/null;
    }
    access_log  #Log_Path#/#Server_Name#.log;
    error_log  #Log_Path#/#Server_Name#.error.log;
}
"###
            }
            (Self::Nginx, true) => {
                r###"server
{
    listen #Port_Nginx#;
    listen #Port_Nginx_SSL# ssl;
    server_name #Server_Alias#;
    index index.php index.html index.htm default.php default.htm default.html;
    root "#Server_Root#";

    ssl_certificate    "#Server_Cert#";
    ssl_certificate_key    "#Server_CertKey#";
    ssl_protocols TLSv1 TLSv1.1 TLSv1.2;
    ssl_ciphers ECDHE-RSA-AES128-GCM-SHA256:HIGH:!aNULL:!MD5:!RC4:!DHE;
    ssl_prefer_server_ciphers on;
    ssl_session_cache shared:SSL:10m;
    ssl_session_timeout 10m;

    #PHP-INFO-START
    include enable-php.conf;
    #PHP-INFO-END

    #REWRITE-START URL rewrite rule reference, modifying this will invalidate the pseudo-static rules set in the panel
    include "#Rewrite_Path#/#Server_Name#.conf";
    #REWRITE-END

    #Files or directories forbidden from access
    location ~ ^/(\.user.ini|\.htaccess|\.git|\.svn|\.project|LICENSE|README.md)
    {
        return 404;
    }

    #Settings related to the directory for one-click SSL certificate verification
    location ~ \.well-known{
        allow all;
    }

    location ~ .*\.(gif|jpg|jpeg|png|bmp|swf)$
    {
        expires      30d;
        error_log off;
        access_log /dev/null;
    }

    location ~ .*\.(js|css)?$
    {
        expires      12h;
        error_log off;
        access_log /dev/null;
    }
    access_log  #Log_Path#/#Server_Name#.log;
    error_log  #Log_Path#/#Server_Name#.error.log;
}
"###
            }
            (Self::Apache, false) => {
                r###"<VirtualHost *:#Port_Apache#>
    ServerAdmin webmaster@example.com
    DocumentRoot "#Server_Root#"
    ServerName #Server_Name#
    ServerAlias #Server_Alias#
    ErrorLog "#Log_Path#/#Server_ID#-error_log"
    CustomLog "#Log_Path#/#Server_ID#-access_log" combined

    # File Access Restrictions
    <Files ~ (\.user.ini|\.htaccess|\.git|\.svn|\.project|LICENSE|README.md)$>
        Require all denied
    </Files>

    # PHP
    <FilesMatch \.php$>
        SetHandler "proxy:fcgi://127.0.0.1:9000"
    </FilesMatch>

    # Directory
    <Directory "#Server_Root#">
        SetOutputFilter DEFLATE
        Options FollowSymLinks
        AllowOverride All
        Require all granted
        DirectoryIndex index.php index.html index.htm default.php default.html default.htm
    </Directory>
</VirtualHost>
"###
            }
            (Self::Apache, true) => {
                r###"<VirtualHost *:#Port_Apache#>
    ServerAdmin webmaster@example.com
    DocumentRoot "#Server_Root#"
    ServerName #Server_Name#
    ServerAlias #Server_Alias#
    ErrorLog "#Log_Path#/#Server_ID#-error_log"
    CustomLog "#Log_Path#/#Server_ID#-access_log" combined

    # File Access Restrictions
    <Files ~ (\.user.ini|\.htaccess|\.git|\.svn|\.project|LICENSE|README.md)$>
        Require all denied
    </Files>

    # PHP
    <FilesMatch \.php$>
        SetHandler "proxy:fcgi://127.0.0.1:9000"
    </FilesMatch>

    # Directory
    <Directory "#Server_Root#">
        SetOutputFilter DEFLATE
        Options FollowSymLinks
        AllowOverride All
        Require all granted
        DirectoryIndex index.php index.html index.htm default.php default.html default.htm
    </Directory>
</VirtualHost>

<VirtualHost *:#Port_Apache_SSL#>
    ServerAdmin webmasterexample.com
    DocumentRoot "#Server_Root#"
    ServerName SSL.#Server_Name#
    ServerAlias #Server_Alias#
    ErrorLog "#Log_Path#/#Server_ID#-error_log"
    CustomLog "#Log_Path#/#Server_ID#-access_log" combined

    #SSL
    SSLEngine On
    SSLCertificateFile "#Server_Cert#"
    SSLCertificateKeyFile "#Server_CertKey#"
    SSLCipherSuite EECDH+AESGCM:EDH+AESGCM:AES256+EECDH:AES256+EDH
    SSLProtocol All -SSLv2 -SSLv3 -TLSv1 -TLSv1.1
    SSLHonorCipherOrder On

    #PHP
    <FilesMatch \.php$>
        SetHandler "proxy:fcgi://127.0.0.1:9000"
    </FilesMatch>

    # File Access Restrictions
    <Files ~ (\.user.ini|\.htaccess|\.git|\.svn|\.project|LICENSE|README.md)$>
        Require all denied
    </Files>

    # Directory
    <Directory "#Server_Root#">
        SetOutputFilter DEFLATE
        Options FollowSymLinks
        AllowOverride All
        Require all granted
        DirectoryIndex index.php index.html index.htm default.php default.html default.htm
    </Directory>
</VirtualHost>
"###
            }
            (Self::Caddy, false) => {
                r###"##HOST-ALL## {
    encode zstd gzip
    import set-log ##LOG-PATH##

    @canonicalPath {
        file {
            try_files {path}/index.php
        }
        not path */
    }

    redir @canonicalPath {path}/ 308

    root * "##ROOT##"

    route {
        import enable-php-select ##PHP-VERSION##
    }

    file_server
}
"###
            }
            (Self::Caddy, true) => {
                r###"##HOST-ALL## {
    encode zstd gzip
    import set-log ##LOG-PATH##

    tls ##SSL##

    @canonicalPath {
        file {
            try_files {path}/index.php
        }
        not path */
    }

    redir @canonicalPath {path}/ 308

    root * "##ROOT##"

    route {
        import enable-php-select ##PHP-VERSION##
    }

    file_server
}
"###
            }
            (Self::Frankenphp, false) => {
                r###"##HOST-ALL## {
    encode zstd br gzip

    log {
        output file "##LOG-PATH##" {
            roll_size 100mb
            roll_keep 5
            roll_keep_for 720h
        }
    }

    @canonicalPath {
        file {
            try_files {path}/index.php
        }
        not path */
    }

    redir @canonicalPath {path}/ 308

    root * "##ROOT##"

    php_server
}
"###
            }
            (Self::Frankenphp, true) => {
                r###"##HOST-ALL## {
    encode zstd br gzip

    log {
        output file "##LOG-PATH##" {
            roll_size 100mb
            roll_keep 5
            roll_keep_for 720h
        }
    }

    @canonicalPath {
        file {
          try_files {path}/index.php
        }
        not path */
    }

    redir @canonicalPath {path}/ 308

    tls ##SSL##

    root * "##ROOT##"

    php_server
}
"###
            }
        }
    }
}
