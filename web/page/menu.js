// The boot menu as the menu app does it, without a picture: either key goes to the next row, any key ends the countdown, Power starts the marked row, and Reset brings the menu back.

export class Menu {
  /** `rows` are one or two firmwares, each with `name` and `version`. */
  constructor(rows) {
    this.rows = rows;
    this.marked = 0;
    this.last = 0;
    this.counts = true;
    /** `menu`, `starting` or `started`. */
    this.state = "menu";
  }

  /** `key` is Left, Right, Power or Reset. Reset works at any time, and what started before it is the last used. */
  press(key) {
    if (key === "Reset") {
      if (this.state !== "menu") this.last = this.marked;
      [this.state, this.marked, this.counts] = ["menu", this.last, true];
    } else if (this.state === "menu") {
      this.counts = false;
      if (key === "Power") this.state = "starting";
      else this.marked = (this.marked + 1) % this.rows.length;
    }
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
