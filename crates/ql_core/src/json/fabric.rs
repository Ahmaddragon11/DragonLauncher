use std::path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR, Path};

use serde::Deserialize;

use crate::{
    DownloadFileError,
    json::{
        V_1_12_2, VersionDetails,
        version::{Arguments, Rule},
    },
};

#[derive(Deserialize, Debug)]
#[allow(non_snake_case)]
pub struct FabricJSON {
    pub mainClassServer: Option<String>,
    pub mainClass: String,
    pub arguments: Option<Arguments>,
    pub libraries: Vec<Library>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Library {
    pub name: String,
    pub url: Option<String>,
    pub rules: Option<Vec<Rule>>,
}

impl Library {
    /// Splits a Maven-style `group:artifact:version` name, validating
    /// every component. Returns `None` for malformed names (missing
    /// components, empty pieces, `.`/`..`, or path separators) instead
    /// of panicking on indexing or producing a traversal path. The
    /// name comes from downloaded JSON, i.e. untrusted input.
    fn maven_parts(&self) -> Option<(&str, &str, &str)> {
        let mut parts = self.name.split(':');
        let group = parts.next()?;
        let artifact = parts.next()?;
        let version = parts.next()?;

        fn valid_part(part: &str) -> bool {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.contains(['/', '\\'])
                && !part.chars().any(|c| c.is_control())
        }
        // The group is dotted (`net.fabricmc`); each segment must be a
        // plain non-empty component too.
        if !valid_part(group)
            || group
                .split('.')
                .any(|seg| seg.is_empty() || seg == ".." || seg.contains(['/', '\\']))
            || !valid_part(artifact)
            || !valid_part(version)
        {
            return None;
        }
        Some((group, artifact, version))
    }

    /// DragonLauncher 0.5.1 and below stored fabric libraries in incorrect locations.
    ///
    /// It still worked then, but is ugly and confusing so we've switched to the new convention
    /// matching other launchers. ([`Library::get_path`]).
    ///
    /// This function exists only for migration.
    ///
    /// Returns an empty string for malformed library names (which then
    /// simply matches nothing on disk instead of panicking).
    pub fn get_old_path(&self) -> String {
        let Some((group, one, two)) = self.maven_parts() else {
            return String::new();
        };
        format!(
            "{}{MAIN_SEPARATOR}{one}{MAIN_SEPARATOR}{two}{MAIN_SEPARATOR}{one}-{two}{MAIN_SEPARATOR}{}.jar",
            group.replace('.', MAIN_SEPARATOR_STR),
            group.replace(' ', "_"),
            one = one,
            two = two,
        )
    }

    #[must_use]
    pub fn get_path_dir(&self) -> String {
        let Some((group, one, two)) = self.maven_parts() else {
            return String::new();
        };
        format!(
            "{}{MAIN_SEPARATOR}{one}{MAIN_SEPARATOR}{two}",
            group.replace('.', MAIN_SEPARATOR_STR),
            one = one,
            two = two,
        )
    }

    #[must_use]
    pub fn get_path(&self) -> String {
        let Some((group, one, two)) = self.maven_parts() else {
            return String::new();
        };
        format!(
            "{}{MAIN_SEPARATOR}{one}{MAIN_SEPARATOR}{two}{MAIN_SEPARATOR}{one}-{two}.jar",
            group.replace('.', MAIN_SEPARATOR_STR),
            one = one,
            two = two,
        )
    }

    #[must_use]
    pub fn get_url(&self) -> Option<String> {
        let (group, p1, p2) = self.maven_parts()?;
        self.url.as_deref().map(|url| {
            format!(
                "{url}{}/{p1}/{p2}/{p1}-{p2}.jar",
                group.replace('.', "/"),
                p1 = p1,
                p2 = p2,
            )
        })
    }

    #[must_use]
    pub fn is_allowed(&self) -> bool {
        crate::json::version::Library {
            downloads: None,
            extract: None,
            name: Some(self.name.clone()),
            rules: self.rules.clone(),
            natives: None,
            url: self.url.clone(),
        }
        .is_allowed()
    }

    #[must_use]
    pub fn is_lwjgl2(&self) -> bool {
        self.name.contains("org.lwjgl.lwjgl:") && self.name.contains(":2.")
    }

    pub async fn download(
        &self,
        libraries_dir: &Path,
        details: &VersionDetails,
    ) -> Result<(), DownloadFileError> {
        if !self.is_allowed() || (self.is_lwjgl2() && details.is_before_or_eq(V_1_12_2)) {
            return Ok(());
        }
        let Some(url) = self.get_url() else {
            return Ok(());
        };
        let path = libraries_dir.join(self.get_path());
        crate::libraries::redownload_library_file(&url, &path).await?;
        Ok(())
    }
}
