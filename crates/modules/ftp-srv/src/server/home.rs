//! Authentication is scoped to a single control connection. Only a successful
//! credential check can construct a Home and acquire a directory capability.
//! Storage has no default filesystem or fallback to the host's root directory.
use super::Accounts;
use async_trait::async_trait;
use std::{
    fmt::{self, Debug},
    path::{Path, PathBuf},
    sync::Mutex,
};
use tokio::io::AsyncRead;
use unftp_core::{
    auth::{
        AuthenticationError, Authenticator, Credentials, Principal, UserDetail, UserDetailError,
        UserDetailProvider,
    },
    storage::{FEATURE_RESTART, Fileinfo, Result as StorageResult, StorageBackend},
};
use unftp_sbe_fs::{Filesystem, Meta};

pub(super) struct Login {
    accounts: Accounts,
    identity: Mutex<Option<(String, Option<Home>)>>,
}

impl Login {
    pub(super) fn new(accounts: Accounts) -> Self {
        Self {
            accounts,
            identity: Mutex::default(),
        }
    }

    // An invalid identity lock must not leave an unaccounted connection alive.
    pub(super) fn belongs_to(&self, user: &str) -> bool {
        match self.identity.lock() {
            Ok(slot) => slot.as_ref().is_some_and(|(name, _)| name == user),
            Err(_) => true,
        }
    }
}

impl Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FTP login")
    }
}

pub(super) struct Home(Filesystem);
impl Debug for Home {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FTP home")
    }
}
impl fmt::Display for Home {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FTP user")
    }
}
impl UserDetail for Home {}

#[async_trait]
impl Authenticator for Login {
    async fn authenticate(
        &self,
        username: &str,
        creds: &Credentials,
    ) -> Result<Principal, AuthenticationError> {
        let password = creds
            .password
            .as_deref()
            .filter(|s| !s.is_empty())
            .ok_or(AuthenticationError::BadPassword)?;
        if username.is_empty() {
            return Err(AuthenticationError::BadPassword);
        }
        // Register before reading so deletion can drain even an in-flight login.
        // Release the identity lock before entering the account store.
        let identity = || {
            self.identity
                .lock()
                .map_err(|_| AuthenticationError::BadPassword)
        };
        *identity()? = Some((username.to_owned(), None));
        let accounts = (self.accounts)().map_err(|_| AuthenticationError::BadPassword)?;
        let account = accounts
            .into_iter()
            .find(|row| row.user == username && row.pass == password)
            .ok_or(AuthenticationError::BadPassword)?;
        // Backslash is a legal macOS filename character. Use exactly the selected root.
        let dir =
            crate::users::directory(&account.dir).map_err(|_| AuthenticationError::BadPassword)?;
        let home = Home(Filesystem::new(dir).map_err(|_| AuthenticationError::BadPassword)?);
        *identity()? = Some((username.to_owned(), Some(home)));
        Ok(Principal {
            username: username.to_owned(),
        })
    }
}

#[async_trait]
impl UserDetailProvider for Login {
    type User = Home;
    async fn provide_user_detail(&self, principal: &Principal) -> Result<Home, UserDetailError> {
        self.identity
            .lock()
            .ok()
            .and_then(|mut slot| {
                slot.as_mut()
                    .filter(|(name, _)| *name == principal.username)?
                    .1
                    .take()
            })
            .ok_or_else(|| UserDetailError::new("Missing authenticated FTP account"))
    }
}

// Delegating all operations through the authenticated user's cap-std handle
// keeps concurrent logins isolated, including symlink and parent traversal.
#[derive(Debug)]
pub(super) struct Storage;
#[async_trait]
impl StorageBackend<Home> for Storage {
    type Metadata = Meta;
    fn supported_features(&self) -> u32 {
        FEATURE_RESTART
    }
    async fn metadata<P: AsRef<Path> + Send + Debug>(
        &self,
        user: &Home,
        path: P,
    ) -> StorageResult<Meta> {
        user.0.metadata(user, path).await
    }
    async fn list<P: AsRef<Path> + Send + Debug>(
        &self,
        user: &Home,
        path: P,
    ) -> StorageResult<Vec<Fileinfo<PathBuf, Meta>>> {
        user.0.list(user, path).await
    }
    async fn get<P: AsRef<Path> + Send + Debug>(
        &self,
        user: &Home,
        path: P,
        offset: u64,
    ) -> StorageResult<Box<dyn AsyncRead + Send + Sync + Unpin>> {
        user.0.get(user, path, offset).await
    }
    async fn put<P: AsRef<Path> + Send + Debug, R: AsyncRead + Send + Sync + Unpin + 'static>(
        &self,
        user: &Home,
        bytes: R,
        path: P,
        offset: u64,
    ) -> StorageResult<u64> {
        user.0.put(user, bytes, path, offset).await
    }
    async fn del<P: AsRef<Path> + Send + Debug>(&self, user: &Home, path: P) -> StorageResult<()> {
        user.0.del(user, path).await
    }
    async fn mkd<P: AsRef<Path> + Send + Debug>(&self, user: &Home, path: P) -> StorageResult<()> {
        user.0.mkd(user, path).await
    }
    async fn rmd<P: AsRef<Path> + Send + Debug>(&self, user: &Home, path: P) -> StorageResult<()> {
        user.0.rmd(user, path).await
    }
    async fn rename<P: AsRef<Path> + Send + Debug>(
        &self,
        user: &Home,
        from: P,
        to: P,
    ) -> StorageResult<()> {
        user.0.rename(user, from, to).await
    }
    async fn cwd<P: AsRef<Path> + Send + Debug>(&self, user: &Home, path: P) -> StorageResult<()> {
        user.0.cwd(user, path).await
    }
}
