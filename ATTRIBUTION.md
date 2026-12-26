# Attribution

Diodorus is built on **PaddleOCR** by the PaddlePaddle team (Baidu),
used under the Apache License 2.0. Full licence text in
`LICENSE-MODEL.md`.

- Upstream project: https://github.com/PaddlePaddle/PaddleOCR
- Light tier (default): PP-OCRv5 mobile models —
  `PP-OCRv5_mobile_det` (4.7 MB) with `en_PP-OCRv5_mobile_rec` for
  English and the per-script `*_PP-OCRv5_mobile_rec` recognition models
  (latin, korean, cyrillic, eslav, arabic, devanagari, th, el, ta, te)
  and `PP-OCRv5_mobile_rec` for Chinese/Japanese.
- High-accuracy tier (Pro): `PP-OCRv5_server_det` and
  `PP-OCRv5_server_rec`.
- Document vision engine (Pro): PaddleOCR-VL (0.9B vision-language
  document parser; current release line PaddleOCR-VL-1.8 with
  PaddleOCR 3.8), installed via the `paddleocr[doc-parser]` extra.
- Runtime installed by `diodorus setup`: `paddlepaddle==3.2.0`,
  `paddleocr==3.8.0`, and `pypdfium2` (PDF rendering; BSD/Apache
  licences) from PyPI. Model weights download from the upstream model
  hosts on first use and are checksum-managed by the runtime.
- Model weights are also mirrored, unmodified, in the companion
  repository https://github.com/SimoesCTT/diodorus-model under the
  same Apache License 2.0, with this attribution.

Benchmark figures quoted for Diodorus are the model publisher's
published measurements:

- PP-OCRv5 detection/recognition tables:
  https://www.paddleocr.ai/v3.0.0/en/version3.x/pipeline_usage/OCR.html
- English recognition model card:
  https://huggingface.co/PaddlePaddle/en_PP-OCRv5_mobile_rec
- PaddleOCR-VL OmniDocBench scores: the PaddleOCR-VL model card and
  technical report (arXiv), via https://github.com/PaddlePaddle/PaddleOCR

Diodorus branding, the Rust CLI, the layout/table reconstruction, the
free/Pro gating and this packaging are by Americo Simoes (OLYSSIPO).
The underlying models and runtime remain Apache 2.0; anyone may use
them commercially with attribution.
