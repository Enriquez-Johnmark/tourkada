use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AuditArea {
    Access,
    Staff,
    Package,
    Departure,
    Booking,
    Company,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    LoggedIn,
    LoginFailed,
    LoginBlocked,
    LoginThrottled,
    LoggedOut,
    PasswordReset,
    PasswordChanged,
    TwoStepAsked,
    TwoStepFailed,
    TwoStepEnabled,
    TwoStepDisabled,
    RecoveryCodeUsed,
    RecoveryCodesRenewed,
    InvitationAccepted,
    StaffInvited,
    StaffInvitationResent,
    StaffPasswordResetSent,
    StaffUpdated,
    StaffSuspended,
    StaffReinstated,
    StaffSignedOut,
    StaffTwoStepReset,
    StaffDeleted,
    PackageCreated,
    PackageUpdated,
    PackagePublished,
    PackageUnpublished,
    PackageArchived,
    PackageRestored,
    DepartureCreated,
    DepartureUpdated,
    DepartureScheduled,
    DepartureConfirmed,
    DepartureCompleted,
    DepartureCancelled,
    DepartureDeleted,
    DepartureStaffChanged,
    BookingCreated,
    BookingUpdated,
    BookingHeld,
    BookingConfirmed,
    BookingCancelled,
    GuestAdded,
    GuestUpdated,
    GuestCancelled,
    LeadGuestChanged,
    GuestArrived,
    GuestNoShow,
    GuestMarkRemoved,
    NoShowOverridden,
    GuestListExported,
    ScheduleCreated,
    ScheduleUpdated,
    ScheduleDeleted,
    BlackoutAdded,
    BlackoutRemoved,
    CompanyCreated,
    CompanyUpdated,
    CompanyDataExported,
    CompanySuspended,
    CompanyReinstated,
    CompanyClosed,
    CompanyReopened,
}

/// One line of history. The database rejects any update or delete.
#[model]
pub struct AuditLog {
    pub id: u64,
    pub actor_id: Option<u64>,
    pub actor_name: Option<String>,
    pub area: AuditArea,
    pub action: AuditAction,
    pub subject_id: Option<u64>,
    pub subject_label: Option<String>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub ip_address: Option<String>,
    pub created_at: Timestamp,
}
