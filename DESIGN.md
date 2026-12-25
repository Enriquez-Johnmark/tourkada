---
name: Tourkada
description: A calm, light working interface in deep teal that takes on each company's own color.
colors:
  background: "oklch(0.985 0.003 200)"
  card: "oklch(1 0 0)"
  foreground: "oklch(0.23 0.015 215)"
  muted-foreground: "oklch(0.49 0.015 215)"
  primary: "#0f5c63"
  primary-foreground: "#fff"
  secondary: "oklch(0.95 0.006 205)"
  accent: "oklch(0.955 0.007 205)"
  destructive: "oklch(0.53 0.2 27)"
  border: "oklch(0.905 0.008 210)"
  input: "oklch(0.64 0.012 210)"
typography:
  page-title:
    fontFamily: Instrument Sans
    fontSize: 1.5rem
    fontWeight: 600
    letterSpacing: -0.025em
  section-title:
    fontFamily: Instrument Sans
    fontSize: 1.125rem
    fontWeight: 600
  body:
    fontFamily: Instrument Sans
    fontSize: 0.875rem
    fontWeight: 400
  label:
    fontFamily: Instrument Sans
    fontSize: 0.875rem
    fontWeight: 500
rounded:
  control: 0.375rem
  panel: 0.5rem
  pill: 9999px
spacing:
  page-gutter: 2rem
  page-gutter-phone: 1rem
  block-gap: 1.5rem
  form-section-gap: 1.25rem
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-foreground}"
    rounded: "{rounded.control}"
  nav-current:
    backgroundColor: "{colors.secondary}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.control}"
  panel:
    backgroundColor: "{colors.card}"
    rounded: "{rounded.panel}"
---

# Design System: Tourkada

This describes the portal and the public booking site as they are built. The tokens match `resources/css/app.css`; that file is the source, so change both together. Product facts are in `PRODUCT.md`.

The two look different on purpose. The portal is a tool, and everything down to “Do's and Don'ts” is about it. The booking site sells trips to guests, and has its own section at the end.

## Overview

Tourkada is a working tool. Staff use it all day, often interrupted, on a desktop or a phone. Layout and controls are the standard ones for web apps, and nothing on a page competes with the task.

One color does the work: buttons, links and the company's name. On a company's site that color is the company's own, so staff can see at a glance which company they are in.

Light only for now.

## Colors

### Primary

- **Deep teal** (`primary`) is Tourkada's own color, used on the Tourkada team's site and by companies that haven't chosen one. White text on it is 7.7:1.
- **A company's brand color** replaces `primary` and the focus ring on that company's site (`components/brand.tsx`).

### Neutral

- **Background** is a cool near-white. **Card** is white, for tables, lists and the sidebar.
- **Foreground** is for text. **Muted foreground** is for hints, secondary lines and unselected navigation (at least 5:1).
- **Secondary** marks the current item in navigation and filters, and neutral badges. **Accent** is the hover state.

`input`, the border of form fields, is 3.2:1 against the page and 3.3:1 against white. It must stay at 3:1 or more.

### Named Rules

- **The Readable Brand Rule.** The server refuses a brand color unless white text on it is at least 4.5:1. Never work around it with dark text on a pale brand color.
- **The One Meaning Rule.** `destructive` means an error, a suspended state or an action that takes something away. A company's color can also be red, so never rely on color alone: always say it in words too.

## Typography

Instrument Sans for everything, in weights 400, 500 and 600.

- **Page title:** 1.5rem, semibold, slightly tight. One per page.
- **Section title:** 1.125rem, semibold.
- **Body and tables:** 0.875rem. **Fields:** 1rem on a phone, 0.9375rem from 768px.
- **Numbers in tables** use tabular figures. Prices are right-aligned.
- Paragraphs stay under about 70 characters a line (`max-w-prose`).

## Layout

- From 768px, a 14rem sidebar with the content in a column up to 64rem wide. Below that, the sidebar becomes a strip at the top with wrapping links.
- Blocks on a page are 1.5rem apart. The panels of a form are 1.25rem apart.
- A page with a form is 48rem wide (`isForm` of `layouts/portal-layout.tsx`), so a label is never far from its field.
- "Back to …" is a small link above the title (`back`), never a button beside the page's actions.
- On a phone, less important table columns are hidden or move under the main one. The page never scrolls sideways.
- Sign-in, invitations and the front door use one narrow centered column (`layouts/auth-layout.tsx`).

## Elevation & Depth

Flat. A one-pixel border and a change of tone separate surfaces. Only dialogs and menus float.

## Shapes

Controls have a 0.375rem radius, and panels 0.5rem. Status badges are pills.

## Components

- **Buttons:** one primary button for a page's main action. Other actions are outline buttons. `destructive` is for closing, deleting and similar. A button is disabled while its request runs.
- **Controls** are 2.75rem high on a phone and 2.5rem from 768px, on white.
- **Fields** (`components/field.tsx`): the label above, a hint or an error below. An error says what is wrong and how to fix it, and marks the field with `aria-invalid`.
- **Panels** (`Section` in `components/form-section.tsx`): each group of fields has a white panel with a title and, where it helps, one line about it. Inside a panel, groups are separated by space or a line, never by another panel.
- **Facts first** (`components/change-list.tsx`): what already exists is shown as facts with a Change button, and the form opens in the same place with Save and Cancel together. `ChangeList` is for facts that change one by one, and `ChangePanel` for facts that change together. A new record is a form from the start.
- **Choices** (`components/choice.tsx`): the whole row can be pressed, and says what the choice does. `CheckChip` is for short words side by side, such as weekdays.
- **Folds** (`components/fold.tsx`): days of an itinerary and parts most trips don't need. The closed row says what is inside. A fold opens by itself when something in it needs attention.
- **Long forms** (`components/form-index.tsx`): with six panels or more, a list of them stays beside the form on wide screens.
- **Save bar** (`SaveBar`): stays at the bottom of a form, with a way out beside it. It says when changes aren't saved yet, and the browser asks before they are lost. If saving fails, the bar says so and focus moves to the first field with an error.
- **Confirm dialog** (`components/confirm-button.tsx`): for actions that affect someone's access, a company or what customers can see. The title asks the question, the text says what will happen, and the button repeats the action. It never says "OK" or "Yes".
- **Tables:** in a white panel with a border. The row's name is the link. Filters sit above at the left, and search at the right.
- **Status badges:** the state in one word. Active and draft are neutral, published is primary, suspended is destructive, and archived, closed and invited are outlined. For a departure, draft and completed are neutral, confirmed is primary, cancelled is outlined in the destructive color, and scheduled and moved are outlined. For a booking or guest, confirmed is primary, held is outlined, expired is neutral and cancelled is as for a departure. A company's own color may be red, so a filled red badge must never be the only difference between confirmed and cancelled.
- **Messages:** the result of an action appears once at the top of the page, with a check icon. It stays in view while someone scrolls, and can be closed.
- **Empty states:** say what is missing and how to add the first one. A search with no results says "No packages match."
- **Menu:** the portal's pages in named groups. On a phone, one button opens it. Someone with four pages or fewer sees them without the button.
- **Settings:** a list of links with a line about each, in named groups. A setting is a page of its own with one thing to save, never a longer form.
- **Setup checklist:** a list of links with a circle or a check. It leaves the navigation when everything is done.

## Do's and Don'ts

- Do use the glossary's words in every label and message.
- Do format prices with `formatPesos`, calendar days with `formatDay`, times of day with `formatTime`, and moments with `formatDate` or `formatDateTime`.
- Do check each screen at 390px wide, with the keyboard, and with a brand color other than teal.
- Don't show a control for a feature that isn't built or a role that can't use it.
- Don't add a colored bar down one side of a box, small capitals above headings, gradient text, glass effects or emoji as icons. Icons come from lucide.
- Don't put cards inside cards.
- Don't use a dialog for a task that fits on the page.

## The Booking Site

The site looks like the best travel sites people already know: a white page, one very large photo, one search bar, and trips shown by their photos (D-077). The company's photos do the selling and its color marks what to press. Everything is under `.site` in `resources/css/app.css` and `layouts/site-layout.tsx`.

- **Ground.** White, with the logo and a short menu in a bar that stays at the top. The large color is kept for the end of every page, where a rounded panel says how to talk to the company.
- **Color.** Every shade comes from the company's one color with `oklch(from …)`: `--brand-tint` for quiet panels and `--brand-line` for lines. White text on the company's color is safe because of the Readable Brand Rule. `tests/browser/pages.spec.ts` checks six colors.
- **Photos.** Large, with rounded corners, and never decorated. Text lies on a photo only at the top of the first page (`components/site-hero.tsx`), over a dark fade that keeps it readable on any photo. The company can choose that photo and the words on it. A headline of more than 30 letters gets smaller. A trip page shows up to five photos side by side and opens all of them on the whole screen. On a phone they are a row to swipe.
- **No photo yet.** `components/island-chart.tsx` draws islands on a sea chart in the company's color. Each trip has islands of its own, always the same.
- **Themes.** An Admin chooses one (D-110). What this section says is Island. `resources/css/app.css` draws the others with other values for the same variables, and `lib/themes.ts` describes them:
  - **Lagoon:** Afacad headings and Figtree text in the company's color on a very pale page, trips and place names on white with a soft shadow, and place names and the first headline in Kaushan Script. Boxes are cream (`--brand-panel`). It has a second color, mango yellow (`--bright`), for the stars and for buttons with `data-bright`. That one is too light for words, so words only stand on it.
  - **Fiesta:** Mona Sans, narrow and very heavy, with first and second titles in capitals, and corners of 0.375rem.
  - **Heritage:** Newsreader headings with Instrument Sans text, square corners and darker lines.
  - A theme never moves things. So a page of the site uses `rounded-pill`, `rounded-3xl` and `rounded-4xl`, never a corner of its own, and `font-place` for the name of a place. Numbered dots stay round everywhere, as on the map.
- **Type.** Mona Sans for everything, wider and bold in headings. Text is 1rem or more, except for small notes.
- **Shape.** Buttons are pills. Photos and panels have corners of 1.5rem, and 2rem when they fill the width. Only what floats above the page has a shadow (`shadow-float`): the search bar, the booking card, the phone's menu and its price bar.
- **Motion.** The first photo settles into place once. A trip's photo grows from the list into its page in browsers that can do it. Photos move closer under the pointer. All of it stays still for people who ask for less motion.
- **Controls** are at least 44px high. Forms use the phone's own date and country pickers.
- **Dates** are a calendar with the price and the seats left on each day (`components/date-calendar.tsx`), and a week of days on the first page (`components/week-strip.tsx`). Days to book have the pale brand color, the chosen one has the full color, and one that can't be booked has a dashed line and says why. It is one of the few places with text of 0.75rem, because seven days have to fit on a phone. The booking card beside it adds up the group. On a phone, the price and a way to the dates stay at the bottom of the screen until the dates are in view.
- **A trip's page** is long, so a row of links stays under the site's bar (`components/section-links.tsx`) and underlines the part on the screen. On a phone it moves sideways by itself. A new part of the page needs a link there, and a heading with `scroll-mt-36`. On a screen lower than 36rem the row moves away with the page.
- **On paper** a trip keeps its words, map and first photo, and loses what only works on a screen (`print:hidden`). The calendar becomes a list of dates (`components/printed-trip.tsx`). Look at a real PDF after a change to that page, because the tests can't see how it looks.
- **A place** (`pages/public/Place.tsx`) opens with its name in very large letters, a few facts, and photos that its trips don't show on their cards. Everything on it comes from trips, reviews and posts, and a part without any is left out. The first page shows two places or more as photos with the name below (`components/place-list.tsx`). Above them, two kinds of trips or more are small photos with the name beside (`components/kind-list.tsx`), so the two lists don't look alike.
- **The route** of a trip is a drawn map (`components/route-map.tsx`): the real coast in the company's color, the same number at each stop as in its day, and a dotted line that joins them in order. Stops that lie too close share a number, such as 2–5. A small picture of the country shows where it is. A trip with fewer than two places has no map, and a day shows only the stops, meals and bed it has.
- **Task pages** (`components/site-page.tsx`) have a large title on white and one column of work. What a customer can do next sits in one tinted panel beside it.
- **A gift voucher** (`components/voucher-card.tsx`) is the company's color above and white below a dashed line, where the code is. Each voucher has islands of its own. It has to look right on paper too, also when the browser prints no backgrounds.
- **A payment receipt** (`pages/public/Receipt.tsx`) is the one plain page of the site: black on white, and one sheet of paper without the frame, the menu and the buttons. The sentence about input tax stays bold.
- **Words.** Say trip, guest and seats. Say plainly how a guest pays, and that the company confirms once the money is there. A company that hasn't said how gets the words for paying later (`site.has.payments`). Never add reviews, figures or claims that the company or its guests didn't give. Stars are the color of the text, because they can't be pressed.

## Tourkada's Own Website

The main address (`pages/Welcome.tsx`) sells Tourkada to tour companies (D-102). It looks like the booking site, in Tourkada's teal, because that is what a company gets.

- **The boat.** `components/seat-demo.tsx` is the one thing to remember: a bangka from above with 12 seats, sold from three places that always show the same number. White, sand and pale teal say who booked, and an icon says it again.
- **No proof we don't have.** No quotes, logos, figures or photos until a real company gives them. Pieces of the product are drawn with real components, and an example is called an example.
- **Say what is missing** as plainly as what works.
