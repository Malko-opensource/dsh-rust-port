//! `src/application-identity.ts` and `src/application-types.ts`: permission-only
//! application matching. Native discovery identifiers stay opaque; attribute
//! values are compared only within the same provider-qualified attribute.

use indexmap::{IndexMap, IndexSet};

/// `ApplicationAttributes`: attribute name to values, in first-seen order.
pub type Attributes = IndexMap<String, Vec<String>>;

/// An observed identity; providers without metadata use the id alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplicationIdentity {
    pub id: String,
    pub attributes: Option<Attributes>,
}

/// `CuaApplicationGrant`: the identity shown to the human before access is granted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplicationGrant {
    pub id: String,
    pub name: String,
    pub executable_path: Option<String>,
    pub icon_path: Option<String>,
}

/// `applicationAttributes`: deduplicated sets, each identity's id added under `cua.id`.
pub fn application_attributes(identities: &[(&str, Option<&Attributes>)]) -> Attributes {
    let mut sets: IndexMap<String, IndexSet<String>> = IndexMap::new();
    for (id, attributes) in identities {
        for (key, values) in attributes.iter().flat_map(|a| a.iter()) {
            sets.entry(key.clone())
                .or_default()
                .extend(values.iter().cloned());
        }
        sets.entry("cua.id".to_owned())
            .or_default()
            .insert((*id).to_owned());
    }
    sets.into_iter()
        .map(|(key, values)| (key, values.into_iter().collect()))
        .collect()
}

/// `matchingApplications`: the connected group of stored records, in storage order.
/// `attributes_of` reads a record's stored attributes.
pub fn matching_applications<'a, T>(
    applications: &'a IndexMap<String, T>,
    identity: &ApplicationIdentity,
    attributes_of: impl Fn(&T) -> Option<&Attributes>,
) -> Vec<(&'a str, &'a T)> {
    let mut matched: IndexMap<&'a str, &'a T> = IndexMap::new();
    let mut attributes = application_attributes(&[(&identity.id, identity.attributes.as_ref())]);
    loop {
        let mut added = false;
        for (id, app) in applications {
            if matched.contains_key(id.as_str()) {
                continue;
            }
            let candidate = application_attributes(&[(id, attributes_of(app))]);
            let overlaps = candidate.iter().any(|(name, values)| {
                values.iter().any(|value| {
                    attributes
                        .get(name)
                        .is_some_and(|known| known.contains(value))
                })
            });
            if !overlaps {
                continue;
            }
            matched.insert(id, app);
            attributes = application_attributes(&[
                (&identity.id, Some(&attributes)),
                (id, attributes_of(app)),
            ]);
            added = true;
        }
        if !added {
            break;
        }
    }
    matched.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attrs(pairs: &[(&str, &[&str])]) -> Attributes {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.iter().map(|s| (*s).to_owned()).collect()))
            .collect()
    }

    // tests/application-identity.spec.ts
    #[test]
    fn retains_single_key_identities_and_closes_chains() {
        let (a, b, c) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));
        assert_eq!(
            application_attributes(&[(&a, None)]),
            attrs(&[("cua.id", &[a.as_str()])])
        );
        let single: IndexMap<String, Option<Attributes>> =
            [(a.clone(), None)].into_iter().collect();
        fn of(x: &Option<Attributes>) -> Option<&Attributes> {
            x.as_ref()
        }
        let id = |id: &str| ApplicationIdentity {
            id: id.to_owned(),
            attributes: None,
        };
        assert_eq!(matching_applications(&single, &id(&a), of).len(), 1);
        assert!(matching_applications(&single, &id(&b), of).is_empty());

        let applications: IndexMap<String, Option<Attributes>> = [
            (a.clone(), Some(attrs(&[("path", &["A"])]))),
            (
                b.clone(),
                Some(attrs(&[("aumid", &["B"]), ("path", &["A"])])),
            ),
            (c.clone(), Some(attrs(&[("other", &["B"])]))),
        ]
        .into_iter()
        .collect();
        let observed = ApplicationIdentity {
            id: c.clone(),
            attributes: Some(attrs(&[("aumid", &["B"])])),
        };
        let ids: Vec<&str> = matching_applications(&applications, &observed, of)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(ids, [b.as_str(), c.as_str(), a.as_str()]);
        let first = attrs(&[("path", &["A", "A"])]);
        let second = attrs(&[("path", &["B"])]);
        assert_eq!(
            application_attributes(&[(&a, Some(&first)), (&b, Some(&second))]),
            attrs(&[("path", &["A", "B"]), ("cua.id", &[a.as_str(), b.as_str()])])
        );
    }
}
