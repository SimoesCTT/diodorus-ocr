# Diodorus — store copy and checkout spec

## Live checkout links (wired 2026-12-26)
- Stripe: https://buy.stripe.com/bJe3co42r7G10xj0nhbbG0B
- Payhip: https://payhip.com/b/BoiKl

Browser tasks for the parent agent. No upstream vendor name anywhere in
store copy, titles, tags or descriptions. No refund policy wording.
Support amexsimoes@gmail.com everywhere.

## Stripe (Singapore account)
- Product: Diodorus Pro
- Price: US$9.00 / month, recurring subscription, billed monthly
- Description: Diodorus Pro — batch OCR for PDFs and photos, unlimited
  pages, Markdown/tables/JSON/CSV export, high-accuracy tier, document
  vision engine, every language, no daily limit. Monthly unlock code
  emailed after payment. Support amexsimoes@gmail.com. No refunds.
- After creation: put the buy.stripe.com URL into `src/main.rs`
  (STRIPE_PRO_URL), README.md (replace the email-to-subscribe line) and
  docs/index.html, push, verify the checkout page shows US$9/month.
  Do not make a payment.

## Payhip (payhip.com/SimoesCTT)
- Title: Diodorus — OCR to Markdown, Tables and JSON (Pro)
- Price: US$9/month subscription if Payhip memberships allow; otherwise
  US$9 digital product for one month of Pro, stated plainly. Do not
  invent a different price without Americo.
- Cover: docs/payhip-cover.png (1600×1600). Gallery: docs/cover.png,
  docs/logo.png.
- File delivered: diodorus-ocr zip (repo archive) — or link-only product
  pointing to GitHub if Payhip allows. Unlock code emailed after
  payment (codes are private, never in the delivered file; private list
  is ~/workspace/your_files/Diodorus-Pro-codes-PRIVATE.txt).
- After creation: put payhip.com/b/... into `src/main.rs` (PAYHIP_URL),
  README.md and docs/index.html, push, verify the live page.

## itch.io (amexsimoesgmailcom) — optional, same rules
- Title: Diodorus — OCR to Markdown, Tables and JSON
- Free demo download (repo zip) with Pro US$9/month via the Stripe link
  in the description; do not advertise Pro as buyable on itch itself
  unless a paid listing is actually created.
- Tags: ocr, pdf, markdown, document, tools, offline. No other tags.

## Listing copy (Payhip / stores)
Diodorus — OCR for PDFs and photos. Markdown, tables and JSON out,
offline on your own machine. Your documents never leave your computer.

Scanned PDFs, photographed pages, receipts, invoices and contracts
become structured text: headings recovered, paragraphs joined, aligned
rows turned into real Markdown tables. Free demo: one file at a time,
3 files a day, first 3 pages, Markdown and plain text, English, light
model tier (~21 MB, runs on CPU). Diodorus Pro (US$9/month): batch
folders, unlimited pages, JSON with boxes and confidence, CSV table
export, the high-accuracy tier, the document vision engine for layout,
tables and formulas, and every language. Monthly unlock code emailed
after payment.

Published figures for the underlying models: light detection 79.0
Hmean at 4.7 MB, English recognition 85.3 average accuracy; the vision
engine reports 97.44 on the OmniDocBench v1.6 document-parsing
benchmark. First run downloads the runtime and models; after that,
fully offline. The vision engine is large and wants a GPU.

Install: Rust binary from GitHub (`cargo install --path .`), then
`diodorus setup`. https://github.com/SimoesCTT/diodorus-ocr
Support amexsimoes@gmail.com. No refunds.
