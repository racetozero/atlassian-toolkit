//! Rust SDK for the Atlassian suite.
//!
//! Every public REST operation of Jira (platform, Software, Service
//! Management and its operations API), Assets, Confluence (v2 and v1),
//! Bitbucket, Compass, Trello, the Atlassian Admin APIs and the audit log is
//! available on Atlassian Cloud and, where Atlassian publishes an OpenAPI
//! document, on Data Center. Operations come from Atlassian's
//! OpenAPI documents, normalized at build time into [`catalog`]s.
//!
//! Each product has a typed API that works the same on Cloud and Data Center:
//!
//! ```no_run
//! # async fn demo() -> atl_sdk::Result<()> {
//! use atl_sdk::Client;
//! use atl_sdk::confluence::PageRef;
//!
//! // Credentials come from `atl auth login` (or ATL_JIRA_URL / ATL_JIRA_TOKEN).
//! let client = Client::from_env(None)?;
//! let page = client.jira().search("assignee = currentUser()", 20, None).await?;
//! for issue in &page.issues {
//!     println!("{} {}", issue.key, issue.summary);
//! }
//! let handbook = client.confluence().page(&PageRef::parse("DOCS:Handbook")?).await?;
//! println!("{}", handbook.markdown);
//! # Ok(())
//! # }
//! ```
//!
//! Any other operation is one [`Client::call`] away:
//!
//! ```no_run
//! # async fn demo(client: atl_sdk::Client) -> atl_sdk::Result<()> {
//! use atl_sdk::CallArgs;
//!
//! let issue = client
//!     .call("jira", "getIssue", &CallArgs::default().param("issueIdOrKey", "PROJ-1"))
//!     .await?;
//! println!("{}", issue.json().unwrap_or_default());
//! # Ok(())
//! # }
//! ```

pub mod admin;
pub mod bitbucket;
pub mod catalog;
pub mod client;
pub mod config;
pub mod confluence;
pub mod docs;
pub mod error;
pub mod jira;
pub mod jsm;
mod json;
pub mod markup;
pub mod oauth;
pub mod paginate;
mod ql;
mod rt;
pub mod schema;
pub mod tasks;
pub mod time;
pub mod trello;

pub use catalog::{Catalog, HttpMethod, Operation, Param, ParamLocation, ServiceDef};
pub use client::{
    CallArgs, Client, DebugLevel, PreparedBody, PreparedRequest, Response, cloud_id, gateway_url,
    set_debug, verify,
};
pub use config::{Auth, Config, Connection, Deployment, Family, Profile};
pub use error::{Error, HttpError, Result};
pub use paginate::Pager;
