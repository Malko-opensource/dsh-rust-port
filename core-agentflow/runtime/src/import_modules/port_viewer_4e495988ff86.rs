//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_viewer_4e495988ff86::C_VIEWER_PAGE as C_VIEWER_PAGE;
pub use crate::scalar_declarations::port_viewer_4e495988ff86::C_VIEWER_NAME_QUERY as C_VIEWER_NAME_QUERY;
pub use crate::wire_records::port_viewer_4e495988ff86::T_ViewerScope as T_ViewerScope;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_status_541e9cc89fcb::C_PEOPLE_PAGE as C_PEOPLE_PAGE;
    pub use crate::scalar_functions::port_urls_0ec2464a41e3::f_isSegment as f_isSegment;
    pub use crate::native_value_bodies::port_urls_0ec2464a41e3::f_repositoryOf as f_repositoryOf;
}
