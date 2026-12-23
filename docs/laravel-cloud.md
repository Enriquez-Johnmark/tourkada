# Put Tourkada on Laravel Cloud

Steps for the trial (W14.1). Everything happens in your browser. [HOSTING.md](planning/HOSTING.md) says why we chose this host.

Use only made-up guests until emails work, a lawyer has read the terms, and a restore was tried.

The names of buttons are from Laravel's pages of December 2026. If one looks different, stop and ask, instead of guessing.

## Before you start

- An account at [Laravel Cloud](https://cloud.laravel.com), with your own payment card.
- A domain name that you control, such as `tourkada.com`. Each company gets an address under it. `<domain>` below stands for yours.
- A password manager. Three secrets go in there.

## 1. Make the environment

1. Create an application from the GitHub repository, on the branch `main`. Give Laravel Cloud access to this repository only.
2. Take the **Starter** plan and the region **Asia Pacific (Singapore)**. The database must be in the same region.
3. Check the build commands. They must be these three:

   ```bash
   npm ci --audit false
   npm run build
   cargo build --release
   ```

4. Leave the deploy commands **empty** for now. If Laravel Cloud fills in `migrate`, take it out. The tables must not belong to the wrong login.

## 2. Add the database

1. Press **Add database** and choose **Laravel Serverless Postgres**, in Singapore.
2. Make the smallest size 0.25 units and the largest 1.
3. Turn **scale to zero** off. The queue worker asks for work all the time, so it would never sleep anyway.
4. Keep the history for **7 days**, so you can go back to any moment in them.

## 3. Add a place for photos

1. Press **Add bucket** and make a new one.
2. Make it **private**. Tourkada shows the photos itself.
3. Make it the **default disk**.

## 4. Choose the size and the workers

Press the App cluster, then:

1. Choose **Flex, 1 GiB**, with one copy.
2. Turn **scale to zero** off. A sleeping app sends no emails.
3. Turn the **Scheduler** on. It sends reminders and cleans up.
4. Under **Background processes**, add one **Queue worker** on the connection `database`.

## 5. Fill in the settings

Put these in the environment's variables:

```ini
APP_NAME="Tourkada"
APP_ENV=production
APP_DEBUG=false
APP_URL=https://<domain>
SESSION_DRIVER=database
CACHE_STORE=database
QUEUE_CONNECTION=database
MAIL_MAILER=log
```

Laravel Cloud makes `APP_KEY` itself. **Copy it to your password manager now.** Guests' birthdays and addresses are encrypted with it, and nobody can read them again if it is lost.

Then deploy. Write down how long the build takes. The logs complain about missing tables until the end of step 6. That is normal.

## 6. Give the app its own database login

The login from Laravel Cloud may skip the rules that keep companies apart ([why](planning/HOSTING.md#the-database-login)). This makes a safe one.

1. Open the **Commands** tab, press **Open console**, and run:

   ```bash
   tourkada platform:database-login
   ```

2. It answers with one line that starts with `postgres`. Copy it to your password manager. Don't send it to anyone, and don't paste it in a chat.
3. Add it to the environment's variables as `DATABASE_URL`. Yours wins over the one from Laravel Cloud.
4. Now set the deploy command:

   ```bash
   tourkada platform:check && tourkada migrate --force
   ```

5. Deploy again. `platform:check` names each setting that isn't safe, and then the tables aren't made.

## 7. Connect the domain

Check first whether the domain already has a website or email. If it does, keep its other records as they are, and don't move its nameservers to Laravel Cloud, because that takes all records along.

1. Under the environment's network settings, press **Add domain** and enter `<domain>`. Choose to **accept traffic on all subdomains**.
2. Laravel Cloud shows the records to add. Add each one where you bought the domain, also the ones for `*` and `_acme-challenge`. Keep `_acme-challenge` for good, because the certificate is renewed through it. At Cloudflare, set that record to **DNS only**.
3. Press **Refresh** until it says connected. That usually takes less than 15 minutes.

## 8. Make the first accounts

1. In the console, run this and answer its questions. It makes your own account in the Tourkada team:

   ```bash
   tourkada platform:admin
   ```

2. Sign in at `https://admin.<domain>`, and set up two-step sign-in.
3. Add two made-up companies. Until a mail service is chosen, invitations are only in the environment's **Logs**. Open their links from there.

## 9. Try what no page could tell us

| Try this | Good when |
| --- | --- |
| How long the build took | Well under 15 minutes |
| Open both companies' addresses on your phone | The lock shows, and each shows its own name |
| While signed in to one company, change the address to a booking of the other | Page not found |
| Open **Audit log** and look at your own sign-in | It shows your own internet address, the one a site such as "what is my IP" shows |
| Add a photo to a package, then deploy again | The photo is still there |
| Book a trip on the booking site | The email appears in the logs within a minute |
| Break the deploy command, such as `false`, and deploy | The old version keeps running |
| Press **Roll back** on the previous deployment | The version before is back |
| Restore the database to an hour ago, into a new one | It works. Write down how long it took |
| Look at the bill after a few days | You know what the history costs |

If the build is too slow, the login can't be made, or the addresses get no certificate, we take the second choice in [HOSTING.md](planning/HOSTING.md).

**About a restore:** it makes a new database next to the old one. Attach it, and put its address in `DATABASE_URL`. Try the same login and password first, and write down whether they work there. The app must keep the same `APP_KEY`.

## If you stop the trial

Delete the environment, the database and the bucket. Each costs money by itself. Then delete the three secrets from your password manager.
