import os

SERVER_MODE = False
DEFAULT_SERVER = '127.0.0.1'
DEFAULT_SERVER_PORT = int(os.environ['FLYENV_PGADMIN_PORT'])
DATA_DIR = os.environ['FLYENV_PGADMIN_DATA']
SQLITE_PATH = os.path.join(DATA_DIR, 'pgadmin4.db')
SESSION_DB_PATH = os.path.join(DATA_DIR, 'sessions')
STORAGE_DIR = os.path.join(DATA_DIR, 'storage')
KERBEROS_CCACHE_DIR = os.path.join(DATA_DIR, 'kerberos')
AZURE_CREDENTIAL_CACHE_DIR = os.path.join(DATA_DIR, 'azure')
LOG_FILE = os.path.join(os.environ['FLYENV_PGADMIN_LOG'], 'pgadmin4.log')
