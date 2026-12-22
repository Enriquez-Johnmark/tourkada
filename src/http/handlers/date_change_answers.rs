use laravel::inertia;
use laravel::prelude::*;

use crate::actions::date_changes;
use crate::http::handlers::date_changes::AnswerForm;
use crate::models::{DateChangeAnswer, User};

/// Record what a guest said by phone. The route group lets only Managers in.
pub async fn update(
    Authenticated(actor): Authenticated<User>,
    date_change_answer: DateChangeAnswer,
    Valid(form): Valid<AnswerForm>,
) -> laravel::Result<Redirect> {
    let booking = date_changes::answer(Some(&actor), date_change_answer.id, form.choice()?).await?;
    inertia::flash("toast", format!("The answer for {} is saved.", booking.reference))?;

    Ok(Redirect::back())
}
