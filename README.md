# Red Carabao

Staff portal for Red Carabao tours. Built with [Laravel for Rust](https://laravel.com/rust/docs), PostgreSQL, Inertia, React, TypeScript, Tailwind and shadcn/ui.

## What works now

- Sign in, sign out and forgotten passwords, with a limit on repeated guesses.
- Three roles: Admin, Manager and Field staff. Admins invite, edit, suspend, sign out and delete staff.
- Tour packages with an itinerary, prices, downpayment policy, guest limits, and draft, published and archived states.
- An audit log of sign-ins and of every staff and package change. The database refuses to edit or delete its entries.

## Set up

You need Rust 1.99 or newer, Node.js 24 and PostgreSQL.

1. Create an empty database named `red_carabao`.
2. Copy the settings file, then set `DATABASE_URL` in `.env` to your database.

    ```bash
    cp .env.example .env
    ```

3. Install the front-end packages, create the app key and create the tables.

    ```bash
    npm install && npm run build && cargo run -- key:generate && cargo run -- migrate
    ```

4. Create the first Admin. It asks for a name, email and password.

    ```bash
    cargo run -- admin:create
    ```

5. Start everything, then open http://localhost:8000.

    ```bash
    npm run dev
    ```

For sample staff and a sample package on your own computer, run `cargo run -- db:seed`. The sample accounts are `admin@example.com`, `manager@example.com` and `field@example.com`, all with the password `password`. The command refuses to run in production.

Emails are written to the log until you choose a mail service with `MAIL_MAILER`.

## Before going live

- Set `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` to the real address.
- Set up a mail service, and keep the queue worker running (`cargo run -- queue:work`). Without it, invitations and password links aren't sent.
- If the app runs behind a load balancer, list it with `trust_proxies` in `src/app.rs`. Otherwise the audit log records the load balancer's address, and invitation links fail.

## Checks

```bash
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

```bash
npm run types:check && npm run check && npm run build
```

## License

The starter files come from Laravel for Rust, used under the license in `LICENSE-laravel-starter.md`.
