use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        // Empty keeps the details until someone deletes them...
        "ALTER TABLE companies ADD COLUMN guest_details_months integer
             CONSTRAINT companies_guest_details_months_check CHECK (guest_details_months BETWEEN 12 AND 120)",
        "ALTER TABLE bookings ADD COLUMN guest_details_deleted_at timestamp",
        // History still can't be rewritten, except that a guest can disappear from it. The app's own role may not
        // update the table at all, so only the function below gets past this...
        "CREATE OR REPLACE FUNCTION reject_audit_log_change() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF TG_OP = 'UPDATE' AND current_setting('app.forgets_guests', true) = 'on'
                 AND to_jsonb(NEW) - 'before' - 'after' = to_jsonb(OLD) - 'before' - 'after' THEN
                 RETURN NEW;
             END IF;

             RAISE EXCEPTION 'audit_logs is append-only';
         END $$",
        // Names, and anything a person typed. A number of guests stays...
        "CREATE FUNCTION without_guests(entry jsonb) RETURNS jsonb LANGUAGE sql IMMUTABLE AS $$
             SELECT CASE WHEN jsonb_typeof(entry -> 'guests') = 'number' THEN entry ELSE entry - 'guests' END
                 - ARRAY['guest', 'reason', 'cancellation_reason', 'note']
         $$",
        "CREATE FUNCTION forget_guests_in_history(booking bigint) RETURNS void LANGUAGE plpgsql
             SECURITY DEFINER SET search_path FROM CURRENT AS $$
         BEGIN
             PERFORM set_config('app.forgets_guests', 'on', true);
             UPDATE audit_logs SET before = without_guests(before), after = without_guests(after)
             WHERE company_id = current_company_id() AND area = 'booking' AND subject_id = booking;
             PERFORM set_config('app.forgets_guests', 'off', true);
         END $$",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
