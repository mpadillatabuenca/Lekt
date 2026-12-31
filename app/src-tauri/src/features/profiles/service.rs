use std::sync::Arc;

use crate::features::profiles::models::{ProfileInfo, ProfilesResponse};
use crate::features::profiles::ports::ProfileStore;
use crate::shared::error::{AppError, AppResult};

pub fn sanitize_profile_name(raw: &str) -> AppResult<String> {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .collect();
    let trimmed = cleaned.trim().to_string();
    if trimmed.is_empty() {
        return Err(AppError::Validation("Profile name is invalid.".into()));
    }
    if trimmed.chars().count() > 40 {
        return Err(AppError::Validation(
            "Profile name is too long (max 40 characters).".into(),
        ));
    }
    Ok(trimmed)
}

pub struct ProfileService {
    store: Arc<dyn ProfileStore>,
}

impl ProfileService {
    pub fn new(store: Arc<dyn ProfileStore>) -> Self {
        Self { store }
    }

    pub fn active_profile(&self) -> AppResult<String> {
        self.store.active_profile_name()
    }

    pub fn list_profile_names(&self) -> AppResult<Vec<String>> {
        self.store.list_profile_names()
    }

    pub fn list_profiles(&self) -> AppResult<ProfilesResponse> {
        let active = self.store.active_profile_name()?;
        let names = self.store.list_profile_names()?;
        let mut profiles = Vec::with_capacity(names.len());
        for name in names {
            let book_count = self.store.count_profile_books(&name).unwrap_or(0);
            profiles.push(ProfileInfo {
                is_active: name == active,
                name,
                book_count,
            });
        }
        Ok(ProfilesResponse {
            active_profile: active,
            profiles,
        })
    }

    pub fn create_profile(&self, name: &str) -> AppResult<ProfilesResponse> {
        let clean = sanitize_profile_name(name)?;
        self.store.ensure_profile_dir(&clean)?;
        self.store.save_active_profile(&clean)?;
        self.list_profiles()
    }

    pub fn switch_profile(&self, name: &str) -> AppResult<String> {
        let clean = sanitize_profile_name(name)?;
        self.store.ensure_profile_dir(&clean)?;
        self.store.save_active_profile(&clean)?;
        Ok(clean)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Mutex;

    struct MockProfileStore {
        active: Mutex<String>,
        profiles: Mutex<BTreeSet<String>>,
        counts: Mutex<BTreeMap<String, usize>>,
    }

    impl MockProfileStore {
        fn new() -> Self {
            let mut set = BTreeSet::new();
            set.insert("Default".to_string());
            let mut counts = BTreeMap::new();
            counts.insert("Default".to_string(), 12);
            Self {
                active: Mutex::new("Default".to_string()),
                profiles: Mutex::new(set),
                counts: Mutex::new(counts),
            }
        }
    }

    impl ProfileStore for MockProfileStore {
        fn active_profile_name(&self) -> AppResult<String> {
            Ok(self.active.lock().unwrap().clone())
        }
        fn save_active_profile(&self, name: &str) -> AppResult<()> {
            *self.active.lock().unwrap() = name.to_string();
            Ok(())
        }
        fn list_profile_names(&self) -> AppResult<Vec<String>> {
            Ok(self.profiles.lock().unwrap().iter().cloned().collect())
        }
        fn count_profile_books(&self, name: &str) -> AppResult<usize> {
            Ok(*self.counts.lock().unwrap().get(name).unwrap_or(&0))
        }
        fn ensure_profile_dir(&self, name: &str) -> AppResult<()> {
            self.profiles.lock().unwrap().insert(name.to_string());
            Ok(())
        }
        fn profile_exists(&self, name: &str) -> AppResult<bool> {
            Ok(self.profiles.lock().unwrap().contains(name))
        }
    }

    #[test]
    fn validates_and_switches_profiles_via_port() {
        let svc = ProfileService::new(Arc::new(MockProfileStore::new()));
        assert!(svc.create_profile("   ").is_err());
        assert!(svc.create_profile(&"x".repeat(41)).is_err());

        let created = svc.create_profile("Demo!").unwrap();
        assert_eq!(created.active_profile, "Demo");
        assert_eq!(created.profiles.len(), 2);

        let switched = svc.switch_profile("Default").unwrap();
        assert_eq!(switched, "Default");
        let list = svc.list_profiles().unwrap();
        let def = list.profiles.iter().find(|p| p.name == "Default").unwrap();
        assert!(def.is_active);
        assert_eq!(def.book_count, 12);
    }
}
