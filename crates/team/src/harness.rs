//! The pages that approved bundles bring, and the agents that the harness of a bundle runs.

use factkeep_contract::{Key, Store, StoreError};

use crate::Error;
use crate::shapes::{BundlePageLine, BundlePages, HarnessAgent, HarnessAgents, Role, Who, Work};
use crate::team::Team;

impl<S: Store> Team<S> {
    /// The pages of every approved bundle. Needs `read`.
    pub async fn bundle_pages(&self, who: &Who) -> Result<BundlePages, Error> {
        self.may(who, Role::Read, "looking at the pages of bundles")?;
        self.refresh().await?;
        let bundles = self.index().bundles();
        let mut pages = Vec::new();
        for key in bundles {
            let approved = match self.approved(&key, None).await {
                Ok(approved) => approved,
                // One that nobody approved, or that cannot be read, brings nothing.
                Err(Error::Invalid(_) | Error::NotFound(_) | Error::Store(StoreError::Unreadable(_))) => {
                    continue;
                }
                Err(error) => return Err(error),
            };
            let line = |(name, page)| BundlePageLine { bundle: key.clone(), name, page };
            pages.extend(approved.bundle.pages.into_iter().map(line));
        }
        Ok(BundlePages { pages })
    }

    /// The agents whose approved folder says that this bundle runs them. Needs `read`, and an agent sees only itself.
    pub async fn harness_agents(&self, who: &Who, bundle: &Key) -> Result<HarnessAgents, Error> {
        self.may(who, Role::Read, "looking at the agents of a bundle")?;
        self.refresh().await?;
        let names = self.index().agents();
        let mut agents = Vec::new();
        for agent in names {
            match self.may_read_messages(who, &agent).await {
                Ok(()) => {}
                Err(Error::Invalid(_) | Error::NotFound(_)) => continue,
                Err(error) => return Err(error),
            }
            // One whose folder cannot be read is run by nobody.
            if self.handbook(&agent).await.unwrap_or_default().harness() != Some(bundle) {
                continue;
            }
            let halted = self.index().halted(&agent);
            agents.push(HarnessAgent { agent, halted, heard_at: None, work: Work::default() });
        }
        Ok(HarnessAgents { bundle: bundle.clone(), agents })
    }
}
