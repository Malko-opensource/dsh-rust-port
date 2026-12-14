//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::brands::port_types_3a0be6fa5b73::f_TeamMessageId as f_TeamMessageId;
pub use crate::brands::port_types_3a0be6fa5b73::f_TeamTaskId as f_TeamTaskId;
pub use crate::error_classes::port_error_5fb6d512c566::C_TeamError as C_TeamError;
pub use crate::error_classes::port_error_5fb6d512c566::TeamError as f_TeamError;
pub use crate::brands::port_types_3a0be6fa5b73::T_TeamId as T_TeamId;
pub use crate::brands::port_types_3a0be6fa5b73::T_TeamMessageId as T_TeamMessageId;
pub use crate::brands::port_types_3a0be6fa5b73::T_TeamTaskId as T_TeamTaskId;
pub use crate::error_classes::port_error_5fb6d512c566::T_TeamError as T_TeamError;
pub use crate::contracts::port_types_3a0be6fa5b73::T_TeamMemberPhase as T_TeamMemberPhase;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_TeamMemberSnapshot as T_TeamMemberSnapshot;
pub use crate::contracts::port_types_3a0be6fa5b73::T_TeamTaskStatus as T_TeamTaskStatus;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_TeamTaskSnapshot as T_TeamTaskSnapshot;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_TeamTaskView as T_TeamTaskView;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_TeamProjection as T_TeamProjection;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_TeamMessageSource as T_TeamMessageSource;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_Config as T_Config;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_CreateTeamTaskRequest as T_CreateTeamTaskRequest;
pub use crate::contracts::port_types_3a0be6fa5b73::T_TeamTaskAction as T_TeamTaskAction;
pub use crate::wire_records::port_types_3a0be6fa5b73::T_UpdateTeamTaskRequest as T_UpdateTeamTaskRequest;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_5fb6d512c566::C_TeamError as C_TeamError;
    pub use crate::error_classes::port_error_5fb6d512c566::TeamError as f_TeamError;
}
