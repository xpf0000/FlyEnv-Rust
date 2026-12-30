//! On Windows the file dialog enters the preview operation directly. Its
//! short-lived ticket is consumed before reading, never exposed to the UI.
use super::{BTreeMap, Error, Mutex, Path, PathBuf, Result, Source, lock};

#[derive(Default)]
pub struct SiteBackupSelection(Mutex<BTreeMap<PathBuf, PathBuf>>);

impl SiteBackupSelection {
    pub fn with_selected<T>(
        &self,
        path: &Path,
        preview: impl FnOnce(&str) -> Result<T>,
    ) -> Result<T> {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|error| Error::new("random", error))?;
        let ticket = format!("{:032x}", u128::from_be_bytes(nonce));
        lock(&self.0)?.insert(PathBuf::from(&ticket), path.to_owned());
        let result = preview(&ticket);
        // Admission can fail before the provider receives the ticket.
        lock(&self.0)?.remove(Path::new(&ticket));
        result
    }

    pub(crate) fn take(&self, ticket: Source) -> Result<Source> {
        let path = lock(&self.0)?
            .remove(&ticket.path)
            .ok_or_else(|| Error::new("staleImport", "Choose a site backup again"))?;
        Ok(Source { path })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_issued_selection_can_be_read_once() {
        let selected = SiteBackupSelection::default();
        let source = Path::new("chosen backup.json");
        let request = |path: &str| selected.take(Source { path: path.into() });
        selected
            .with_selected(source, |ticket| {
                assert!(request("chosen backup.json").is_err());
                assert!(request("../host.json").is_err());
                assert_eq!(request(ticket)?.path, source);
                assert!(request(ticket).is_err());
                Ok(())
            })
            .unwrap();
        let mut abandoned = String::new();
        let result: Result<()> = selected.with_selected(source, |ticket| {
            abandoned = ticket.to_string();
            Err(Error::new("closing", "closing"))
        });
        assert!(result.is_err());
        assert!(request(&abandoned).is_err());
        assert!(lock(&selected.0).unwrap().is_empty());
    }
}
