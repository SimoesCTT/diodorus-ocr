# Diodorus — OCR to Markdown, tables and JSON

![Diodorus — golden bust, scroll dissolving into structured tables, corn emblem](docs/cover.png)

**PDFs and photos in. Clean Markdown, tables and JSON out. Offline, on
your own machine — your documents never leave your computer.**

Diodorus reads scanned PDFs, photographed pages, receipts, invoices,
contracts and book pages, and hands back structured text you can paste
into notes, feed to a spreadsheet, or pipe into your own tools. No
account, no cloud upload, no per-page credits.

Diodorus is a Rust command-line tool — std only, zero dependencies, one
small binary. It drives a local OCR model runtime; the reading-order,
heading, paragraph and table reconstruction that turns recognised lines
into Markdown is Diodorus's own Rust code.

Landing page: https://simoesctt.github.io/diodorus-ocr/
Model card and weights: https://github.com/SimoesCTT/diodorus-model

## Pricing — pay to use

| | Free demo | Diodorus Pro — US$9/month |
|---|---|---|
| Files | 1 at a time, 3 a day | Batch: many files or a whole folder |
| Pages | First 3 pages | Unlimited |
| Output | Markdown, plain text | Markdown, plain text, **JSON** (boxes + confidence), **CSV** tables |
| Model tier | Light tier (~21 MB) | Light + **high-accuracy tier** + **document vision engine** (layout, tables, formulas, charts) |
| Languages | English | English, Chinese, Japanese, Korean, Latin scripts, Cyrillic, Arabic, Devanagari, Thai, Greek, Tamil, Telugu and more |
| Daily limit | 3 files | None |

**Subscribe to Diodorus Pro (US$9/month):** [Stripe checkout](https://buy.stripe.com/bJe3co42r7G10xj0nhbbG0B) or [Payhip](https://payhip.com/b/BoiKl). Your monthly unlock code is emailed after payment. After payment you are emailed a monthly unlock code:

```bash
diodorus unlock YOUR-CODE
diodorus status
```

A code unlocks Pro until the end of its month; a fresh code is emailed
on each renewal. Support: amexsimoes@gmail.com. No refunds.

## Install

```bash
git clone https://github.com/SimoesCTT/diodorus-ocr
cd diodorus-ocr
cargo install --path .     # builds the Rust binary: diodorus
diodorus setup             # fetches the OCR runtime (one-time)
```

The light model (~21 MB: detection + recognition) downloads on first
use and then runs fully offline on CPU. Input: PDF, PNG, JPG, WebP,
BMP, TIFF and GIF. PDF pages are rendered locally at 200 dpi.

Pro extras, fetched only if you ask:

```bash
diodorus setup --vision    # document vision engine (large; GPU recommended)
```

## Use

```bash
# Free demo: one file, Markdown
diodorus ocr scan.pdf
diodorus ocr scan.pdf -o scan.md
diodorus ocr photo.jpg --format txt

# Pro: JSON with boxes and confidence, CSV tables
diodorus ocr invoice.pdf --format json -o invoice.json
diodorus ocr report.pdf --format csv -o tables.csv

# Pro: high-accuracy tier, vision engine, other languages
diodorus ocr contract.pdf --tier server -o contract.md
diodorus ocr paper.pdf --engine vl -o paper.md
diodorus ocr lettre.png --lang latin

# Pro: a whole folder at once
diodorus ocr invoices/ --format md --output-dir markdown/
```

## What the output looks like

Headings are recovered from relative type size, paragraphs are joined,
and runs of aligned multi-cell rows become real Markdown tables:

```markdown
# Quarterly Report

Revenue grew in every region and costs fell again.

| Item | Qty | Price |
| --- | --- | --- |
| Corn | 12 | $9 |
| Oil | 3 | $4 |
```

## Benchmarks (published figures for the underlying models)

The light tier Diodorus ships by default:

| Stage | Size | Published score |
|---|---:|---:|
| Text detection | 4.7 MB | 79.0 Hmean (general set) |
| Text recognition (English) | ~14 MB | 85.3 average accuracy |
| Text recognition (multilingual) | 16 MB | 81.29 average accuracy |

The high-accuracy tier (Pro) trades size for score: 84.3 MB detection
at 83.8 Hmean, 81 MB recognition at 86.38 average accuracy.

The document vision engine (Pro) is a 0.9-billion-parameter
vision-language model that reads whole pages — text, tables, formulas
and charts — into Markdown and JSON. Its publisher reports 97.44
overall on the OmniDocBench v1.6 document-parsing benchmark and 94.67
on photographed, skewed and warped pages.

These are the model publisher's measurements, cited as published, not
Diodorus's independent testing; sources in `ATTRIBUTION.md`.

## Honest limits

- First run downloads the runtime and models; after that, fully offline.
  If the model download host is unreachable on your network, set
  `PADDLE_PDX_MODEL_SOURCE=modelscope` and run again.
- The light tier is CPU-friendly and fast. The vision engine is large
  and wants a GPU for comfortable speed; on CPU it will be slow.
- In the light tier, table reconstruction is geometric (aligned rows
  become tables). Complex merged-cell tables are the vision engine's job.
- Handwriting, vertical text and rare characters are supported by the
  models, but accuracy varies — check important documents.
- Diodorus is a command-line tool. There is no graphical interface yet.

## Licence

- **Diodorus wrapper code** (this repo): Source-Available Licence 1.0 —
  individual use open; Linux distributions may not package or
  redistribute without prior written permission. See `LICENSE`.
- **Underlying OCR models and runtime**: Apache License 2.0, full text
  in `LICENSE-MODEL.md`, attribution in `ATTRIBUTION.md`. You may use
  them commercially, keeping the licence and attribution notices.

## Support

amexsimoes@gmail.com — Americo Simoes (OLYSSIPO).
