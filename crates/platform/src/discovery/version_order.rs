//! Replay Version.ts ordering without walking the filesystem twice.
//!
//! Native discovery visits owned locations first so a user-supplied alias
//! cannot mask the verified origin of an installation. versionLocalFetch
//! instead visits custom directories before the app tree. Its checkedDir set
//! skips a repeat even when the second root has a larger depth budget.
//! Record the edges of the bounded scan, then follow them in renderer order.
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Default)]
struct Directory {
    same_as: Option<usize>,
    bin: Option<PathBuf>,
    children: Vec<usize>,
}

#[derive(Default)]
pub(super) struct VersionOrder {
    directories: Vec<Directory>,
    roots: [Vec<(usize, usize)>; 6],
}

impl VersionOrder {
    pub(super) fn enter(
        &mut self,
        existing: Option<usize>,
        parent: Option<usize>,
        source: &str,
        depth: usize,
    ) -> usize {
        let index = existing.unwrap_or_else(|| {
            self.directories.push(Directory::default());
            self.directories.len() - 1
        });
        if let Some(parent) = parent {
            self.directories[parent].children.push(index);
        } else {
            let group = match source {
                "Custom" => 1,
                "PATH" => 2,
                "FlyEnv" => 3,
                "Homebrew" => 4,
                "PoC" => 5,
                _ => 0,
            };
            self.roots[group].push((index, depth));
        }
        index
    }

    pub(super) fn found(&mut self, index: usize, bin: &Path) {
        self.directories[index].bin = Some(bin.to_owned());
    }

    /// Only deduplicate the display order. A system walk and a custom walk
    /// still validate their own candidates and retain distinct children.
    pub(super) fn same_directory(&mut self, earlier: usize, later: usize) {
        self.directories[later].same_as = Some(earlier);
    }

    pub(super) fn finish(
        self,
        mut bins: BTreeMap<PathBuf, &'static str>,
    ) -> Vec<(PathBuf, &'static str)> {
        let mut pending: Vec<_> = self.roots.into_iter().flatten().rev().collect();
        let mut seen = vec![false; self.directories.len()];
        let mut result = Vec::with_capacity(bins.len());
        while let Some((index, depth)) = pending.pop() {
            let directory = &self.directories[index];
            if std::mem::replace(&mut seen[directory.same_as.unwrap_or(index)], true) {
                continue;
            }
            if let Some(bin) = &directory.bin {
                if let Some(row) = bins.remove_entry(bin) {
                    result.push(row);
                }
            } else if depth > 0 {
                pending.extend(
                    directory
                        .children
                        .iter()
                        .rev()
                        .map(|child| (*child, depth - 1)),
                );
            }
        }
        // versionFilterSame pops the unique rows before a stable versionSort.
        result.reverse();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_alias_does_not_expand_an_already_visited_system_directory() {
        // / visits /usr with depth zero. The independent, user-authorized
        // walk sees /usr/local, but Version.ts skips the second /usr visit.
        let mut order = VersionOrder::default();
        let root = order.enter(None, None, "System", 1);
        let usr = order.enter(None, Some(root), "System", 0);
        let custom = order.enter(None, None, "Custom", 1);
        order.same_directory(usr, custom);
        let local = order.enter(None, Some(custom), "Custom", 0);
        let bin = PathBuf::from("/usr/local/bin/meilisearch");
        order.found(local, &bin);
        assert!(order.finish(BTreeMap::from([(bin, "Custom")])).is_empty());
    }

    #[test]
    fn shallow_custom_visit_precedes_a_deeper_app_walk_but_can_name_a_subdirectory() {
        for explicit in [false, true] {
            let mut order = VersionOrder::default();
            let app = order.enter(None, None, "FlyEnv", 2);
            let package = order.enter(None, Some(app), "FlyEnv", 1);
            let dist = order.enter(None, Some(package), "FlyEnv", 0);
            let bin = PathBuf::from("/home/app/sub/1/meilisearch");
            order.found(dist, &bin);
            order.enter(Some(app), None, "Custom", 1);
            if explicit {
                order.enter(Some(dist), None, "Custom", 1);
            }
            let rows = order.finish(BTreeMap::from([(bin, "FlyEnv")]));
            assert_eq!(rows.len(), usize::from(explicit));
        }
    }
}
