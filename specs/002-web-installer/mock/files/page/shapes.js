// Shapes of readers for the draft, in mm from the top left of the front. A key is on an edge, `at` where it begins, or on the front as [x, y, w, h].
export const SHAPES = {
  "Xteink X4 Pro": { body: [69, 111], screen: [6.5, 5.3, 56, 91], keys: [
    { role: "Left", edge: "left", at: 25, long: 14.7 }, { role: "Power", edge: "right", at: 10.3, long: 6.8 }, { role: "Right", edge: "right", at: 25, long: 14.7 },
    { role: "Reset", edge: "top", at: 53.3, long: 5.2 }, { role: "Home", touch: [34.5, 102.6, 9] }] },
  "Xteink X4C": { body: [69, 114], screen: [6.5, 5.7, 55.8, 91.9], keys: [
    { role: "Left", edge: "left", at: 23.5, long: 13.7 }, { role: "Power", edge: "right", at: 11.8, long: 5.2 }, { role: "Right", edge: "right", at: 23.5, long: 13.7 },
    { role: "Reset", edge: "top", at: 53.1, long: 5.2 }, { role: "Back, OK", front: [12.4, 110.3, 21.1, 1.7] }, { role: "Previous, next", front: [35.3, 110.3, 21, 1.7] }] },
  "Xteink X4": { body: [69, 114], screen: [6.6, 5.6, 55.9, 92], keys: [
    { role: "Power", edge: "right", at: 19.2, long: 9.7 }, { role: "Left", edge: "right", at: 44.4, long: 9.9 }, { role: "Right", edge: "right", at: 54.3, long: 10.2 }, { role: "Reset", edge: "right", at: 75, long: 4.6 },
    { role: "Back", front: [12.5, 110.4, 10.5, 1.7] }, { role: "OK", front: [23, 110.4, 10.6, 1.7] }, { role: "Previous", front: [35.4, 110.4, 10.6, 1.7] }, { role: "Next", front: [46, 110.4, 10.5, 1.7] }] },
  "Xteink X3": { body: [63.7, 97.6], screen: [5.9, 5.5, 51.9, 77.8], keys: [
    { role: "Left", edge: "left", at: 16.3, long: 15.8 }, { role: "Right", edge: "right", at: 16.3, long: 15.8 }, { role: "Reset", edge: "top", at: 8.2, long: 8.2 }, { role: "Power", edge: "top", at: 47.3, long: 8.2 },
    { role: "Back, OK", front: [11.5, 93.2, 19, 2] }, { role: "Previous, next", front: [33.2, 93.2, 19.1, 2] }] },
  "M5Stack Paper S3": { body: [67, 121.5], corner: 3, screen: [4.3, 5.2, 58.3, 103.7], keys: [{ role: "Power", edge: "right", at: 95.4, long: 9.9 }] },
  "M5Stack PaperMono": { body: [61, 101], corner: 3, screen: [5.1, 4.9, 50.8, 86.4], keys: [
    { role: "Up", edge: "left", at: 7.6, long: 9.7 }, { role: "Down", edge: "left", at: 19.6, long: 9.8 }, { role: "Power", edge: "left", at: 51.7, long: 9.7 }] },
  "M5Stack Paper v1.1": { body: [67, 118.6], corner: 3, screen: [4.4, 4.4, 58.3, 103.7], keys: [{ role: "Wheel, press for Power", edge: "right", at: 52.4, long: 12.5 }] },
  "LilyGo T5": { body: [68.7, 129.15], corner: 11.1, screen: [5.2, 11.3, 58.3, 103.7], keys: [
    { role: "Reset", edge: "right", at: 72.1, long: 4.7 }, { role: "Power", edge: "right", at: 84.1, long: 4.7 }, { role: "Boot", edge: "left", at: 72.1, long: 4.7 }, { role: "User key", edge: "left", at: 84.1, long: 4.7 },
    { role: "Home", touch: [34.4, 119.8, 8.6] }] },
  "EEGO A4": { body: [68.1, 99.2], corner: 12, screen: [5.5, 5.1, 57.5, 80.8], keys: [
    { role: "Side key", edge: "top", at: 42.9, long: 11.8 }, { role: "Side key", edge: "right", at: 11.1, long: 11.7 }, { role: "Side key", edge: "right", at: 26.1, long: 11.9 }, { role: "Home", touch: [34.3, 92.4, 2.8] }] },
  "Seeed Sticky": { body: [65.5, 106], corner: 1.5, screen: [6.8, 6, 51.8, 86.4], keys: [
    { role: "Side key", edge: "right", at: 11.2, long: 6.7 }, { role: "Side key", edge: "right", at: 22.9, long: 9.7 }, { role: "Side key", edge: "right", at: 33.7, long: 10.2 }] },
  "Waveshare ePaper 3.97": { body: [60, 99.5], corner: 2, screen: [4.2, 3.6, 51.8, 86.4], keys: [
    { role: "Rocker", edge: "left", at: 15.2, long: 10.1 }, { role: "Power", edge: "right", at: 14.4, long: 2.3 }, { role: "Boot", edge: "right", at: 24.1, long: 2.5 }] },
  "Metalio E-INK4": { body: [63.7, 107], screen: [5.4, 5.4, 52.1, 87.1], keys: [
    { role: "Side key", edge: "right", at: 20.8, long: 8.7 }, { role: "Side key", edge: "right", at: 38.7, long: 20.9 }, { role: "Side key", edge: "right", at: 69, long: 2.5 },
    { role: "Home", touch: [9, 99, 7.3] }, { role: "Previous", front: [26.5, 96.1, 13.6, 5.8] }, { role: "Next", front: [43.4, 96.1, 13.7, 5.8] }] },
  "Metalio E-INK4 Plus": { body: [71, 122], screen: [6.4, 5.7, 58, 103.8], keys: [
    { role: "Menu", edge: "right", at: 21.9, long: 13.7 }, { role: "Previous, next", edge: "right", at: 42.5, long: 27.4 }, { role: "Power", edge: "right", at: 76.8, long: 7.1 },
    { role: "Home", touch: [9.2, 115, 6.2] }, { role: "Previous", front: [37.4, 112.6, 12.5, 4.7] }, { role: "Next", front: [52.3, 112.6, 12.4, 4.7] }] },
  "MindReset Read Pico": { body: [66.2, 117.5], screen: [3.8, 3.8, 58.7, 105.2], keys: [
    { role: "Side key", edge: "right", at: 47.7, long: 9.8 }, { role: "Touch key", front: [14.6, 112.7, 1.7, 0.6] }, { role: "Touch key", touch: [33.05, 112.9, 2.1] }, { role: "Touch key", front: [49.9, 112.7, 1.7, 0.6] }] },
  "OnePage Reader": { body: [66.5, 116], corner: 5, screen: [5.7, 5.9, 55.1, 92.2], keys: [
    { role: "Power", edge: "right", at: 19.9, long: 9.2 }, { role: "Previous, next", edge: "right", at: 43.4, long: 17.2 }, { role: "Reset", edge: "right", at: 86.3, long: 1.3 },
    { role: "Back", front: [7.1, 109.9, 11.7, 2.7] }, { role: "Left, right", front: [22.7, 109.9, 21, 2.7] }, { role: "Confirm", front: [47.7, 109.9, 11.7, 2.7] }] },
};
