"""Register and reconcile the FlyEnv desktop connection in the private pgAdmin 9.17 store."""
import json
from pathlib import Path
from secrets import token_urlsafe
import sys

mode, package, port = sys.argv[1:4]
sys.path.insert(0, package)
import config
from pgadmin import create_app
from pgadmin.model import Role, Server, User, db
from pgadmin.tools.user_management import create_user
from pgadmin.utils.constants import INTERNAL

port = int(port)
app = create_app(config.APP_NAME + '-cli')
with app.test_request_context():
    users = User.query.filter_by(username=config.DESKTOP_USER, auth_source=INTERNAL)
    user = users.one_or_none()
    if user is None and mode == 'create':
        role = Role.query.filter_by(name='Administrator').one()
        password = token_urlsafe(48)
        success, _ = create_user({'email': config.DESKTOP_USER, 'role': role.id, 'active': True,
                                  'auth_source': INTERNAL, 'newPassword': password, 'confirmPassword': password})
        if not success:
            raise RuntimeError('Desktop user initialization failed')
        user = users.one()
    if not (user and user.active and user.email == config.DESKTOP_USER
            and any(r.name == 'Administrator' for r in user.roles)):
        raise RuntimeError('Desktop administrator identity has changed')
    if mode == 'create':
        sys.exit(0)
    matches = Server.query.filter_by(user_id=user.id, name='FlyEnv PostgreSQL', host='127.0.0.1',
                                     maintenance_db='postgres', username='root')
    identity = Path(config.DATA_DIR) / 'flyenv-registration.json'
    if mode == 'record':
        server = matches.filter_by(port=port).one()
    elif mode == 'reconcile':
        previous = json.loads(identity.read_text())
        if previous['userId'] != str(user.id):
            raise RuntimeError('Desktop identity has changed')
        server = matches.filter_by(id=int(previous['serverId'])).one()
    else:
        raise RuntimeError('Unknown desktop action')
    if server.servergroup is None or server.servergroup.name != 'Servers':
        raise RuntimeError('Server group identity has changed')
    if mode == 'record':
        if (server.connection_params or {}).get('sslmode') != 'prefer':
            raise RuntimeError('Server initialization did not finish')
        with identity.open('x') as output:
            json.dump({'userId': str(user.id), 'serverId': str(server.id)}, output)
    else:
        server.port = port
        server.connection_params = dict(server.connection_params or {}, sslmode='prefer')
        db.session.commit()
