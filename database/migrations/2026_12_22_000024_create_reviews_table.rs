use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            // Off until an Admin turns it on, because it writes to every guest...
            table.boolean("asks_for_reviews").default(false);
        })
        .await?;

    tx.schema()
        .create("reviews", |table| {
            table.id();
            table.big_integer("company_id");
            table.big_integer("booking_id");
            table.big_integer("tour_package_id");
            table.integer("rating");
            // The name the guest wants on the site, which can differ from the booking's...
            table.string("author").length(60);
            table.text("body").nullable();
            table.date("travelled_on");
            table.text("reply").nullable();
            table.timestamp("replied_at").nullable();
            // Set while it is off the site...
            table
                .enumeration(
                    "hidden_because",
                    ["offensive", "private_details", "other_subject", "guest_asked"],
                )
                .nullable();
            table.timestamps();

            table.unique(["company_id", "booking_id"]);
            table.index(["company_id", "tour_package_id"]);
            table
                .foreign(["company_id", "booking_id"])
                .references("bookings", ["company_id", "id"])
                .cascade_on_delete();
            table
                .foreign(["company_id", "tour_package_id"])
                .references("tour_packages", ["company_id", "id"])
                .cascade_on_delete();
        })
        .await?;

    for statement in [
        "ALTER TABLE reviews
         ADD CONSTRAINT reviews_rating_check CHECK (rating BETWEEN 1 AND 5),
         ADD CONSTRAINT reviews_reply_check CHECK ((reply IS NULL) = (replied_at IS NULL))",
        "SELECT isolate_by_company('reviews')",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
