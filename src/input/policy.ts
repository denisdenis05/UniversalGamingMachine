export type Action =
  | "previous"
  | "next"
  | "left"
  | "right"
  | "up"
  | "down"
  | "confirm"
  | "cancel"
  | "home"
  | "options";
export interface Frame {
  buttons: Action[];
  x: number;
  y: number;
}
const directions = new Set<Action>(["left", "right", "up", "down"]);
/** Edges for activation/shoulders. Navigation alone repeats after 360ms, then every 130ms. */
export class InputPolicy {
  private held = new Map<Action, number>();
  private axis: Action | null = null;
  reset() {
    this.held.clear();
    this.axis = null;
  }
  step(frame: Frame, now: number): Action[] {
    const buttons = new Set(frame.buttons);
    // Hysteresis: a deflected stick must cross 0.55, then return below 0.35.
    const magnitude = Math.max(Math.abs(frame.x), Math.abs(frame.y));
    if (magnitude < 0.35) this.axis = null;
    else if (magnitude > 0.55)
      this.axis =
        Math.abs(frame.x) > Math.abs(frame.y)
          ? frame.x < 0
            ? "left"
            : "right"
          : frame.y < 0
            ? "up"
            : "down";
    if (this.axis) buttons.add(this.axis);
    // Ignore contradictory D-pad directions rather than oscillate the focus.
    if (buttons.has("left") && buttons.has("right")) {
      buttons.delete("left");
      buttons.delete("right");
    }
    if (buttons.has("up") && buttons.has("down")) {
      buttons.delete("up");
      buttons.delete("down");
    }
    const result: Action[] = [];
    for (const action of this.held.keys())
      if (!buttons.has(action)) this.held.delete(action);
    for (const action of buttons) {
      const due = this.held.get(action);
      if (due === undefined) {
        result.push(action);
        this.held.set(action, now + 360);
      } else if (directions.has(action) && now >= due) {
        result.push(action);
        this.held.set(action, now + 130);
      }
    }
    return result;
  }
}
export const wrapTab = (tab: number, delta: number) => (tab + delta + 4) % 4;
