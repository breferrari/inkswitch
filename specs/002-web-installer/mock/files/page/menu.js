// The boot menu as the menu app does it, without a picture: either key goes to the other row, any key ends the countdown, Power starts the marked row, and Reset brings the menu back.

export class Menu {
  /** `rows` are two firmwares, each with `name` and `version`. */
  constructor(rows) {
    this.rows = rows;
    this.marked = 0;
    this.last = 0;
    this.counts = true;
    /** `menu`, `starting` or `started`. */
    this.state = "menu";
  }

  get keys() {
    return this.state === "started" ? ["Reset"] : ["Left", "Right", "Power"];
  }

  press(key) {
    if (key === "Reset") {
      if (this.state !== "menu") this.last = this.marked;
      [this.state, this.marked, this.counts] = ["menu", this.last, true];
      return;
    }
    if (this.state === "starting" || !this.keys.includes(key)) return;
    this.counts = key === "Reset";
    if (key === "Power") this.state = "starting";
    else if (key === "Reset") [this.state, this.last] = ["menu", this.marked];
    else this.marked = 1 - this.marked;
  }

  /** A tap marks the row and starts it. */
  tap(row) {
    if (this.state !== "menu") return;
    this.marked = row;
    this.press("Power");
  }

  /** The firmware shows its first picture. */
  arrive() {
    if (this.state === "starting") this.state = "started";
  }

  /** What changed, in words. */
  get told() {
    const { name } = this.rows[this.marked];
    return { menu: `${name} is marked`, starting: `Starting ${name}`, started: `${name} started` }[this.state];
  }
}
