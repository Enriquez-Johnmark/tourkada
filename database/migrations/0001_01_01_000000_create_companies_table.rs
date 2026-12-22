use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Requests switch to this role, which has to obey the row policies even when the login is a superuser...
    tx.query(
        "DO $$ BEGIN
             CREATE ROLE tourkada_app NOLOGIN;
         EXCEPTION WHEN duplicate_object OR unique_violation THEN NULL;
         END $$",
    )
    .statement()
    .await?;

    tx.query(
        "DO $$ BEGIN
             -- Since PostgreSQL 16, creating a role doesn't include permission to switch to it.
             IF NOT pg_has_role(
                 current_user,
                 'tourkada_app',
                 CASE WHEN current_setting('server_version_num')::int >= 160000 THEN 'SET' ELSE 'MEMBER' END
             ) THEN
                 EXECUTE format('GRANT tourkada_app TO %I', current_user);
             END IF;
         END $$",
    )
    .statement()
    .await?;

    for grant in [
        "ALTER DEFAULT PRIVILEGES GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO tourkada_app",
        "ALTER DEFAULT PRIVILEGES GRANT USAGE, SELECT ON SEQUENCES TO tourkada_app",
    ] {
        tx.query(grant).statement().await?;
    }

    // `app.tenant` holds a company's ID, `platform`, or `nobody`. When it's missing, no row matches...
    tx.query(
        "CREATE OR REPLACE FUNCTION current_company_id() RETURNS bigint LANGUAGE sql STABLE AS $$
             SELECT CASE WHEN current_setting('app.tenant', true) ~ '^[0-9]+$'
                 THEN current_setting('app.tenant', true)::bigint END
         $$",
    )
    .statement()
    .await?;

    tx.query(
        "CREATE OR REPLACE FUNCTION is_platform() RETURNS boolean LANGUAGE sql STABLE AS $$
             SELECT coalesce(current_setting('app.tenant', true) = 'platform', false)
         $$",
    )
    .statement()
    .await?;

    // Every table with a `company_id` column must be passed to this function by the migration that creates it...
    tx.query(
        "CREATE OR REPLACE FUNCTION isolate_by_company(target regclass) RETURNS void LANGUAGE plpgsql AS $$
         BEGIN
             EXECUTE format('ALTER TABLE %s ALTER COLUMN company_id SET DEFAULT current_company_id()', target);
             EXECUTE format('ALTER TABLE %s ADD FOREIGN KEY (company_id) REFERENCES companies ON DELETE RESTRICT', target);
             EXECUTE format('ALTER TABLE %s ENABLE ROW LEVEL SECURITY', target);
             EXECUTE format('ALTER TABLE %s FORCE ROW LEVEL SECURITY', target);
             EXECUTE format('CREATE POLICY own_company ON %s USING (company_id = current_company_id())', target);
         END $$",
    )
    .statement()
    .await?;

    tx.schema()
        .create("companies", |table| {
            table.id();
            table.string("name");
            table.string("slug").length(40).unique();
            table
                .enumeration("status", ["active", "suspended", "closed"])
                .default("active");
            table.string("contact_email").nullable();
            table.string("contact_phone").length(50).nullable();
            table.text("address").nullable();
            table.string("dot_accreditation").length(100).nullable();
            table.string("brand_color").length(7).nullable();
            table.string("email_sender_name").nullable();
            table.text("booking_terms").nullable();
            table.text("cancellation_policy").nullable();
            table.timestamps();
        })
        .await?;

    for statement in [
        "ALTER TABLE companies ENABLE ROW LEVEL SECURITY",
        "ALTER TABLE companies FORCE ROW LEVEL SECURITY",
        "CREATE POLICY own_company ON companies USING (id = current_company_id())",
        "CREATE POLICY platform ON companies USING (is_platform())",
        // A company can't add another company, even under its own ID...
        "CREATE POLICY platform_inserts ON companies AS RESTRICTIVE FOR INSERT WITH CHECK (is_platform())",
        "CREATE POLICY platform_deletes ON companies AS RESTRICTIVE FOR DELETE USING (is_platform())",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
