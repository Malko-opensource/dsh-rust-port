//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::data_closure_fragments::port_graphql_35547a5da2bb::C_CHECKS_QUERY as C_CHECKS_QUERY;
pub use crate::data_closure_fragments::port_graphql_35547a5da2bb::C_THREADS_QUERY as C_THREADS_QUERY;
pub use crate::scalar_functions::port_graphql_35547a5da2bb::C_HEAD_QUERY as C_HEAD_QUERY;
pub use crate::scalar_functions::port_graphql_35547a5da2bb::C_PULL_REQUEST_COMMITS_QUERY as C_PULL_REQUEST_COMMITS_QUERY;
pub use crate::native_predicates::port_graphql_35547a5da2bb::f_hasGraphqlFields as f_hasGraphqlFields;
pub use crate::public_types::port_graphql_35547a5da2bb::T_PageResult as T_PageResult;
pub use crate::wire_records::port_graphql_35547a5da2bb::T_PullRequestCommits as T_PullRequestCommits;
pub(crate) mod imports {
    pub use crate::scalar_functions::port_urls_93154810bd47::f_isCommit as f_isCommit;
}
