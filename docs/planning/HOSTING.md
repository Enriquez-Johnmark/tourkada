# Where Tourkada could run

A comparison for OQ-004, from the providers' own pages on 23 December 2026. Prices are in US dollars and before tax. The owner chose to try Laravel Cloud (D-103), and [these are the steps](../laravel-cloud.md).

**Recommendation: Laravel Cloud, in Singapore.** DigitalOcean is the second choice.

## What Tourkada needs

- **One program that runs in three ways:** the site, the queue worker that sends emails, and the schedule that runs every minute. The worker asks the database for work all the time, so the database never sleeps.
- **About 185 MB of memory** for all three, with the site under load. Redrawing one large photo may take up to 256 MB more, so 1 GB is safe and 512 MB is tight.
- **A release build of 6 minutes** on 4 processors, starting from nothing. The database with the sample company is 22 MB.
- **PostgreSQL 15 or newer** where we may create a role, because the row policies depend on `tourkada_app`.
- **A wildcard address** with a certificate, so that each company gets its own (`<company>.<domain>`).
- **Private file storage** that works like S3, for photos and logos.
- **Singapore**, the closest region that all of these offer.

The memory, the build time and the size were measured on our own machine, not at a host.

## Side by side

The monthly cost is our own sum for a first company with little traffic: 1 GB for the site where it is sold, the worker, the schedule, the smallest database with point-in-time restore, and storage for photos.

| | Laravel Cloud | DigitalOcean | Fly.io | Render | Railway | Your own server |
| --- | --- | --- | --- | --- | --- | --- |
| Monthly cost | About $34, or $49 on the team plan | About $42 | About $55 | About $53, or $78 on the team plan | About $20 to $25 | About $21 |
| Database backups | Any moment in up to 30 days. Its price isn't published | Any moment in 7 days, included | 10 days | 3 days, or 7 on the team plan | About 4 weeks | You build them |
| Wildcard address | Yes | Yes | Yes, $1 a month | Yes | Yes | You set it up |
| Runs the schedule each minute | Built in | Only as an extra worker | Only as an extra process | Only as an extra worker | Not found | You set it up |
| Undo a release | The one before | The last 10 | Yes, by hand | The last 5 or 15 | Within 3 to 5 days | You build it |
| Photo storage | Yes, private | Yes | From a partner | Not ready for real use | Yes, private | From someone else |
| Longest build | 15 minutes | 1 hour | Not found | 2 hours | Not found | No limit |
| Knows this framework | Yes, same makers | Rust in general | Through a Dockerfile | Rust in general | Not found | No |

## Why Laravel Cloud

- The makers of our framework run it. The worker, the schedule, file storage and certificates are switches, not things we build and keep working.
- It costs the least of the hosts that fit, apart from Railway.
- It has SOC 2 Type 2 and ISO 27001 reports, and an agreement about personal data that a lawyer can read (OQ-009).
- We aren't locked in. Tourkada needs only PostgreSQL, storage that works like S3, and a place for one program.

**What speaks against it**

- A build may take 15 minutes at most. Ours took 6 on our machine, and theirs may be slower. Later builds reuse earlier work.
- The price of keeping the database's history isn't on their pages.
- Support for Rust is new.
- The cheapest plan keeps logs for one day.

## Why not the others

- **DigitalOcean** is a good second choice: fixed prices, longer builds, and backups included. We would run the schedule ourselves, and pay for storage and each process separately.
- **Fly.io** costs more for a database with point-in-time restore, and more of the setup is ours.
- **Render** has no photo storage for real use yet, and nothing between 512 MB and 2 GB.
- **Railway** had a break-in in October 2026. Secret settings of up to 1.85% of its workspaces were read. It reported this openly, but we would keep guests' details there.
- **Your own server** is cheap, but someone must update it, watch it and restore it at night. That someone would be you.

## The database login

Laravel Cloud and DigitalOcean hand out a login that may **skip row policies**. Requests stay safe, because `tenancy::within` switches to `tourkada_app`. But code that forgets to enter a company would then read every company. We tried it with the sample data: such a login saw all 18 bookings, and a plain login saw none.

So at any host, `platform:database-login` makes a second, plain login that owns the database, and only that one goes to the app. `platform:check` stops a release that uses another. The host's own login stays out of the app's settings.

## Try it before deciding for good

A trial answers what no page says. Stop and take DigitalOcean if one of the first three fails.

1. A build finishes well within 15 minutes.
2. The plain login can be made, and the migrations run with it.
3. Two companies open on their own addresses with a certificate.
4. A restore of the database works, and we write down how long it took (W14.2).
5. The first bill shows what the history costs.

## Sources

- Laravel Cloud: [prices](https://laravel.com/cloud/pricing.md), [Laravel Rust guide](https://laravel.com/cloud/docs/deploy-guides/laravel-rust.md), [Postgres](https://laravel.com/cloud/docs/resources/databases/postgres.md), [domains](https://laravel.com/cloud/docs/domains.md), [workers](https://laravel.com/cloud/docs/workers.md), [releases](https://laravel.com/cloud/docs/deployments.md), [storage](https://laravel.com/cloud/docs/resources/object-storage.md), [compliance](https://laravel.com/cloud/docs/compliance.md), [legal](https://laravel.com/legal). Its Postgres is run by Neon: [roles](https://neon.com/docs/manage/roles).
- DigitalOcean: [App Platform prices](https://docs.digitalocean.com/products/app-platform/details/pricing/), [limits](https://docs.digitalocean.com/products/app-platform/details/limits/), [jobs](https://docs.digitalocean.com/products/app-platform/how-to/manage-jobs/), [releases](https://docs.digitalocean.com/products/app-platform/how-to/manage-deployments/), [domains](https://docs.digitalocean.com/products/app-platform/how-to/manage-domains/), [PostgreSQL prices](https://docs.digitalocean.com/products/databases/postgresql/details/pricing/), [logins](https://docs.digitalocean.com/products/databases/postgresql/how-to/modify-user-privileges/), [Spaces prices](https://docs.digitalocean.com/products/spaces/details/pricing/), [servers](https://www.digitalocean.com/pricing/droplets).
- Fly.io: [prices](https://docs.fly.io/about/pricing), [Postgres](https://fly.io/mpg.md), [regions](https://docs.fly.io/reference/regions), [going back](https://docs.fly.io/blueprints/rollback-guide).
- Render: [prices](https://render.com/pricing.md), [backups](https://render.com/docs/postgresql-backups), [domains](https://render.com/docs/custom-domains), [builds](https://render.com/docs/build-pipeline), [going back](https://render.com/docs/rollbacks), [storage in early access](https://render.com/articles/how-does-render-map-to-aws-lambda-sqs-sns-and-s3).
- Railway: [prices](https://railway.com/pricing), [restore](https://docs.railway.com/volumes/point-in-time-recovery), [storage](https://docs.railway.com/storage-buckets), [the October break-in](https://blog.railway.com/p/incident-report-october-security-incident).

How the sums were made, per month:

- **Laravel Cloud:** plan $5 with $5 of use included, 1 GB $14, database 0.25 unit × 730 hours × $0.106 = $19.35, 1 GB of data $0.50. The team plan costs $15 more. The history and the photos come on top.
- **DigitalOcean:** site 1 GB $12, worker $5, schedule $5, database $15, storage $5.
- **Fly.io:** site 1 GB $8.50, worker and schedule about $4.70 together, database $38 with 10 GB for $2.80, wildcard certificate $1. Photos come on top. Email support is $29 more.
- **Render:** site 2 GB $25, worker and schedule $7 together, database $19, about 5 GB of data $1.50. The team plan costs $25 more. Photos would go to another service.
- **Railway:** the $20 team plan, with $20 of use included.
- **Your own server:** 2 GB $12, daily backups $3.60, storage $5.
