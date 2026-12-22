use laravel::db::Transaction;

/// Some entries kept a name, a typed text or a customer's internet address after their details were deleted.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "CREATE OR REPLACE FUNCTION reject_audit_log_change() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF TG_OP = 'UPDATE' AND current_setting('app.forgets_guests', true) = 'on'
                 AND to_jsonb(NEW) - ARRAY['before', 'after', 'ip_address']
                     = to_jsonb(OLD) - ARRAY['before', 'after', 'ip_address'] THEN
                 RETURN NEW;
             END IF;

             RAISE EXCEPTION 'audit_logs is append-only';
         END $$",
        "CREATE OR REPLACE FUNCTION without_guests(entry jsonb) RETURNS jsonb LANGUAGE sql IMMUTABLE AS $$
             SELECT CASE WHEN jsonb_typeof(entry -> 'guests') = 'number' THEN entry ELSE entry - 'guests' END
                 - ARRAY['guest', 'lead_guest', 'reason', 'cancellation_reason', 'over_capacity_reason', 'note', 'email']
         $$",
        // An entry without an account is the customer's own, or the server's, which has no address...
        "CREATE OR REPLACE FUNCTION forget_guests_in_history(booking bigint) RETURNS void LANGUAGE plpgsql
             SECURITY DEFINER SET search_path FROM CURRENT AS $$
         BEGIN
             PERFORM set_config('app.forgets_guests', 'on', true);
             UPDATE audit_logs
             SET before = without_guests(before),
                 after = without_guests(after),
                 ip_address = CASE WHEN actor_id IS NOT NULL THEN ip_address END
             WHERE company_id = current_company_id() AND area = 'booking' AND subject_id = booking;
             PERFORM set_config('app.forgets_guests', 'off', true);
         END $$",
        // Repeat it for those who were deleted before...
        "DO $$
         DECLARE company bigint;
         BEGIN
             PERFORM set_config('app.tenant', 'platform', true);
             FOR company IN SELECT id FROM companies LOOP
                 PERFORM set_config('app.tenant', company::text, true);
                 PERFORM forget_guests_in_history(id) FROM bookings
                 WHERE company_id = company AND guest_details_deleted_at IS NOT NULL;
             END LOOP;
             PERFORM set_config('app.tenant', '', true);
         END $$",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
