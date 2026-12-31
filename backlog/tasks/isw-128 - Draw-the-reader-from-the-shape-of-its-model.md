---
id: ISW-128
title: Draw the reader from the shape of its model
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T12:10:17Z'
updated_date: '2026-12-31T13:37:26Z'
field_updated_at:
  status: '2026-12-31T13:37:26.397Z'
  assignee: '2026-12-31T13:04:16.035Z'
  content: '2026-12-31T13:37:24.840Z'
labels:
  - US1
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/mock/README.md
documentation:
  - doc-2
ordinal: 112000
workflow_history:
  - at: '2026-12-31T12:10:19Z'
    status: To Do
  - at: '2026-12-31T13:04:16Z'
    from: To Do
    status: In Progress
  - at: '2026-12-31T13:36:47Z'
    checked: {ac: [1]}
  - at: '2026-12-31T13:36:50Z'
    checked: {ac: [2]}
  - at: '2026-12-31T13:36:53Z'
    checked: {ac: [3]}
  - at: '2026-12-31T13:36:56Z'
    checked: {ac: [4]}
  - at: '2026-12-31T13:36:59Z'
    checked: {ac: [5]}
  - at: '2026-12-31T13:37:02Z'
    checked: {ac: [6]}
  - at: '2026-12-31T13:37:05Z'
    checked: {ac: [7]}
  - at: '2026-12-31T13:37:09Z'
    checked: {ac: [8]}
  - at: '2026-12-31T13:37:12Z'
    checked: {ac: [9]}
  - at: '2026-12-31T13:37:15Z'
    checked: {ac: [10]}
  - at: '2026-12-31T13:37:26Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/page/drawn-reader.js, web/style.css and the data of the models. The drawing of the reader is made by hand once, and lacks the left key and Reset. Give each supported model a shape as data: body, screen, and each key with its edge, place, length and role. The page draws it, switches it with the picked model and marks a key by its role. No model is named in web/ (principle V). Asked for by the maintainer on 2026-12-31. For the X4 Pro: Reset is on the top edge towards the right, Power on the right edge at the top, the right page key below it, the left one across from that, and Home is a touch key at the bottom. The maintainer said so, and the overview in the maker's X4 Pro user guide shows the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A model without a shape gets a plain outline without keys, and none that is wrong
- [x] #2 The X4 Pro is drawn from its data with all five keys at their places
- [x] #3 The menu in the drawing fits each shape, also on a phone
- [x] #4 Every brand and model can be picked. One that doesn't work yet is drawn with its own shape, its screen says so, and the page doesn't go on and says why
- [x] #5 The drawn keys can be pressed, with a pointer and with the keyboard. Each says what it does in the boot menu, and one of a model that doesn't work yet says only its name
- [x] #6 There are no other buttons for the keys than the drawn ones. A pressed key goes in for a moment, unless the owner asks for less motion
- [x] #7 The keys are outlined, stand out of the body, and fill when pointed at or pressed. The dots of the shadow are fainter than the outline, in light and dark
- [x] #8 A label on a marked key is small, stands outside the reader, and covers neither text nor the drawn screen
- [x] #9 Power is marked where the page asks to wake the reader
- [x] #10 The first screen and the step that connects are those of the mock, with the facts and the footer
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Shapes found on 2026-12-31, in mm from the top left of the front. "Drawing" is a drawing or guide of the maker. "Photo" is measured from a picture, about 0.5 mm off.

| Model | Body | Source of the shape | Not certain |
|---|---|---|---|
| Xteink X4 Pro | 69 x 111 | Drawing: X4 Pro User Guide, page 3. Page keys and Power measured on a reader | The body's size is from a review site |
| Xteink X4C | 69 x 114 | Drawing: X4 Classic User Guide, page 3 | The body's size is from a review site |
| Xteink X4 | 69 x 114 | Drawing: X4 User Guide, page 3 | The body's size is from a review site |
| Xteink X3 | 63.7 x 97.6 | Drawing: X3 User Guide, page 3 | The body's size is from a review site |
| M5Stack Paper S3 | 67 x 121.5 | Drawing: docs.m5stack.com/en/core/PaperS3 | |
| M5Stack PaperMono | 61 x 101 | Drawing: docs.m5stack.com/en/core/PaperMono | |
| M5Stack Paper v1.1 | 67 x 118.6 | Drawing: docs.m5stack.com/en/core/paper_v1.1 | Which way of the wheel is Left. Reset is on the back |
| LilyGo T5 | 68.7 x 129.15 | Drawing: Xinyuan-LilyGO/T5S3-4.7-e-paper-PRO, DXF/H752.dxf | Which T5 is meant. This is the T5 E-Paper S3 Pro |
| Waveshare ePaper 3.97 | 60 x 99.5 | Drawing: waveshare.com/esp32-s3-epaper-3.97.htm | Which way up a book is shown |
| OnePage Reader | 66.5 x 116 | Drawing: MoveCall/onepage-reader, mechanical/c61 | |
| EEGO A4 | 68.1 x 99.2 | Photo: comparisontabl.es/e-readers/eegoread-a4 | Which key is Power |
| Seeed Sticky | 65.5 x 106 | Photo. The body is from Seeed's datasheet | Which key is Power |
| Metalio E-INK4 | 63.7 x 107 | Photo: comparisontabl.es | The order of the side keys |
| Metalio E-INK4 Plus | 71 x 122 | Photo: comparisontabl.es | |
| MindReset Read Pico | 66.2 x 117.5 | Photo: dot.mindreset.tech/docs/read_0 | What the side key does |

A key's role that is not certain is checked before the page tells anybody to press it.

Built: installer/core/src/shape.rs reads the shapes, web/page/shape.js draws one, keys.js has what the keys do, drawn-reader.js the menu and the still screens. Put beside the mock in Chromium, dark, light, at 800 px and as a phone, for all 15 models: the pictures are the same, but for about 100 faint pixels at an edge on the step that connects, in a wide window. The coming-soon page draws with the same parts and keeps its texts.
<!-- SECTION:NOTES:END -->
