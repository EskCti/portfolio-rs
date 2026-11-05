use shared_kernel::EntityId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdminUserEvent {
    PasswordResetRequested { admin_user_id: EntityId },
    PasswordResetCompleted { admin_user_id: EntityId },
    PasswordChanged { admin_user_id: EntityId },
}
