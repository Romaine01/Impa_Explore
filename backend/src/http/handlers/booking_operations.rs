use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::{
    accounts::{Account, Role},
    booking_operations::{
        self, GuidePaymentDecision, GuidePolicyDraft, RefundResolutionDraft, RescheduleProposalDraft,
        TouristPaymentReport, TransferRequestDraft, TransportConfirmationDraft, TransportOptionDraft,
    },
};

fn require(account: &Account, role: Role) -> laravel::Result<()> {
    if account.role != role || !account.has_verified_email() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct GuidePolicyInput {
    reservation_fee_required: bool,
    default_reservation_fee: String,
    accepted_payment_methods: String,
    payment_deadline_hours: i32,
    balance_settlement_terms: String,
    cancellation_deadline_hours: i32,
    cancellation_policy: String,
    refund_conditions: String,
    rescheduling_conditions: String,
    participant_transfer_allowed: bool,
    participant_transfer_policy: String,
    no_show_policy: String,
    additional_instructions: String,
    payment_instructions: String,
    messenger_url: String,
}

#[laravel::input]
pub struct TransportOptionItem {
    mode: String,
    available: bool,
    fee: String,
    capacity: i32,
    pickup_location_note: String,
    meeting_point: String,
    pickup_time: String,
    instructions: String,
    shared_for_joiners: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GuideTransportInput {
    options: Vec<TransportOptionItem>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TransportConfirmationInput {
    confirmed: bool,
    pickup_location: String,
    designated_meeting_point: String,
    pickup_time: String,
    instructions: String,
    additional_charges: Option<String>,
    additional_charges_note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TouristPaymentInput {
    amount: String,
    payment_date: String,
    payment_method: String,
    payment_reference: String,
    payment_type: String,
    remarks: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GuidePaymentInput {
    payment_id: Option<String>,
    amount: Option<String>,
    payment_date: Option<String>,
    payment_method: Option<String>,
    payment_reference: Option<String>,
    payment_type: Option<String>,
    verification_status: String,
    remarks: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DetailedCancelInput {
    category: String,
    reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RefundResolutionInput {
    status: String,
    reported_amount: String,
    reported_date: String,
    notes: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DecisionWithReasonInput {
    decision: String,
    reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RescheduleProposalInput {
    proposed_date: String,
    proposed_time: String,
    reason: String,
    meeting_point: String,
    transportation_note: String,
    itinerary_note: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TransferRequestInput {
    replacement_name: String,
    replacement_email: String,
    replacement_phone: String,
    notes: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NoShowReportInput {
    no_show_date: String,
    participant_summary: String,
    reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReasonOnlyInput {
    reason: String,
}

pub async fn guide_policy(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        json!({ "data": booking_operations::get_guide_policy(&account.id).await? }),
    ))
}

pub async fn save_guide_policy(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<GuidePolicyInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    let saved = booking_operations::save_guide_policy(
        &account.id,
        GuidePolicyDraft {
            reservation_fee_required: form.reservation_fee_required,
            default_reservation_fee: form.default_reservation_fee,
            accepted_payment_methods: form.accepted_payment_methods,
            payment_deadline_hours: form.payment_deadline_hours,
            balance_settlement_terms: form.balance_settlement_terms,
            cancellation_deadline_hours: form.cancellation_deadline_hours,
            cancellation_policy: form.cancellation_policy,
            refund_conditions: form.refund_conditions,
            rescheduling_conditions: form.rescheduling_conditions,
            participant_transfer_allowed: form.participant_transfer_allowed,
            participant_transfer_policy: form.participant_transfer_policy,
            no_show_policy: form.no_show_policy,
            additional_instructions: form.additional_instructions,
            payment_instructions: form.payment_instructions,
            messenger_url: form.messenger_url,
        },
    )
    .await?;
    Ok(Json(json!({ "data": saved })))
}

pub async fn guide_transportation(Authenticated(account): Authenticated<Account>) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        json!({ "data": booking_operations::get_guide_transportation(&account.id).await? }),
    ))
}

pub async fn save_guide_transportation(
    Authenticated(account): Authenticated<Account>,
    Valid(form): Valid<GuideTransportInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    let drafts = form
        .options
        .into_iter()
        .map(|item| TransportOptionDraft {
            mode: item.mode,
            available: item.available,
            fee: item.fee,
            capacity: item.capacity,
            pickup_location_note: item.pickup_location_note,
            meeting_point: item.meeting_point,
            pickup_time: item.pickup_time,
            instructions: item.instructions,
            shared_for_joiners: item.shared_for_joiners,
        })
        .collect();
    Ok(Json(
        json!({ "data": booking_operations::save_guide_transportation(&account.id, drafts).await? }),
    ))
}

pub async fn confirm_transportation(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<TransportConfirmationInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        booking_operations::confirm_booking_transportation(
            &account.id,
            &id,
            TransportConfirmationDraft {
                confirmed: form.confirmed,
                pickup_location: form.pickup_location,
                designated_meeting_point: form.designated_meeting_point,
                pickup_time: form.pickup_time,
                instructions: form.instructions,
                additional_charges: form.additional_charges,
                additional_charges_note: form.additional_charges_note,
            },
        )
        .await?,
    ))
}

pub async fn tourist_report_payment(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<TouristPaymentInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        booking_operations::report_tourist_payment(
            &account.id,
            &id,
            TouristPaymentReport {
                amount: form.amount,
                payment_date: form.payment_date,
                payment_method: form.payment_method,
                payment_reference: form.payment_reference,
                payment_type: form.payment_type,
                remarks: form.remarks,
            },
        )
        .await?,
    ))
}

pub async fn guide_record_payment(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<GuidePaymentInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        booking_operations::record_guide_payment(
            &account.id,
            &id,
            GuidePaymentDecision {
                payment_id: form.payment_id,
                amount: form.amount,
                payment_date: form.payment_date,
                payment_method: form.payment_method,
                payment_reference: form.payment_reference,
                payment_type: form.payment_type,
                verification_status: form.verification_status,
                remarks: form.remarks,
            },
        )
        .await?,
    ))
}

pub async fn tourist_cancel_detailed(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<DetailedCancelInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        booking_operations::cancel_booking_detailed(&id, &account.id, "tourist", &form.category, &form.reason).await?,
    ))
}

pub async fn guide_cancel_detailed(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<DetailedCancelInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        booking_operations::cancel_booking_detailed(&id, &account.id, "guide", &form.category, &form.reason).await?,
    ))
}

pub async fn guide_update_refund(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<RefundResolutionInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        booking_operations::update_refund_resolution(
            &account.id,
            &id,
            RefundResolutionDraft {
                status: form.status,
                reported_amount: form.reported_amount,
                reported_date: form.reported_date,
                notes: form.notes,
            },
        )
        .await?,
    ))
}

pub async fn tourist_respond_refund(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<DecisionWithReasonInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        booking_operations::respond_refund_resolution(&account.id, &id, &form.decision, &form.reason).await?,
    ))
}

pub async fn guide_propose_reschedule(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<RescheduleProposalInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        booking_operations::propose_reschedule(
            &account.id,
            &id,
            RescheduleProposalDraft {
                proposed_date: form.proposed_date,
                proposed_time: form.proposed_time,
                reason: form.reason,
                meeting_point: form.meeting_point,
                transportation_note: form.transportation_note,
                itinerary_note: form.itinerary_note,
            },
        )
        .await?,
    ))
}

pub async fn tourist_respond_reschedule(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<DecisionWithReasonInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        booking_operations::respond_reschedule(&account.id, &id, &form.decision, &form.reason).await?,
    ))
}

pub async fn tourist_request_transfer(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<TransferRequestInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        booking_operations::request_transfer(
            &account.id,
            &id,
            TransferRequestDraft {
                replacement_name: form.replacement_name,
                replacement_email: form.replacement_email,
                replacement_phone: form.replacement_phone,
                notes: form.notes,
            },
        )
        .await?,
    ))
}

pub async fn guide_decide_transfer(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<DecisionWithReasonInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        booking_operations::decide_transfer(&account.id, &id, &form.decision, &form.reason).await?,
    ))
}

pub async fn guide_report_no_show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<NoShowReportInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Guide)?;
    Ok(Json(
        booking_operations::report_no_show(
            &account.id,
            &id,
            &form.no_show_date,
            &form.participant_summary,
            &form.reason,
        )
        .await?,
    ))
}

pub async fn tourist_dispute_no_show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    Valid(form): Valid<ReasonOnlyInput>,
) -> laravel::Result<Json<Value>> {
    require(&account, Role::Tourist)?;
    Ok(Json(
        booking_operations::dispute_no_show(&account.id, &id, &form.reason).await?,
    ))
}
