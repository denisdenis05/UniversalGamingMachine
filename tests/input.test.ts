import { describe, it, expect } from "vitest";
import { InputPolicy, wrapTab, type Frame } from "../src/input/policy";
const frame = (buttons: Frame["buttons"] = [], x = 0, y = 0): Frame => ({
  buttons,
  x,
  y,
});
describe("controller input safety", () => {
  it("activates once for held X and re-arms after release", () => {
    const p = new InputPolicy();
    expect(p.step(frame(["confirm"]), 0)).toEqual(["confirm"]);
    expect(p.step(frame(["confirm"]), 5000)).toEqual([]);
    p.step(frame(), 5001);
    expect(p.step(frame(["confirm"]), 5010)).toEqual(["confirm"]);
  });
  it("opens Options once per press rather than toggling while held", () => {
    const p = new InputPolicy();
    expect(p.step(frame(["options"]), 0)).toEqual(["options"]);
    expect(p.step(frame(["options"]), 1000)).toEqual([]);
    p.step(frame(), 1001);
    expect(p.step(frame(["options"]), 1002)).toEqual(["options"]);
  });
  it("wraps all four tabs in both directions", () => {
    expect(wrapTab(0, -1)).toBe(3);
    expect(wrapTab(3, 1)).toBe(0);
  });
  it("does not repeat shoulders", () => {
    const p = new InputPolicy();
    expect(p.step(frame(["next"]), 0)).toEqual(["next"]);
    expect(p.step(frame(["next"]), 1000)).toEqual([]);
  });
  it("uses dead zone and hysteresis without diagonal oscillation", () => {
    const p = new InputPolicy();
    expect(p.step(frame([], 0.3, 0.2), 0)).toEqual([]);
    expect(p.step(frame([], 0.7, 0.1), 1)).toEqual(["right"]);
    expect(p.step(frame([], 0.4, 0.1), 2)).toEqual([]);
    p.step(frame([], 0.2, 0), 3);
    expect(p.step(frame([], 0.7, 0), 4)).toEqual(["right"]);
  });
  it("repeats direction only after delay at a bounded interval", () => {
    const p = new InputPolicy();
    expect(p.step(frame(["down"]), 0)).toEqual(["down"]);
    expect(p.step(frame(["down"]), 359)).toEqual([]);
    expect(p.step(frame(["down"]), 360)).toEqual(["down"]);
    expect(p.step(frame(["down"]), 489)).toEqual([]);
    expect(p.step(frame(["down"]), 490)).toEqual(["down"]);
  });
  it("ignores conflicting directions", () => {
    expect(new InputPolicy().step(frame(["left", "right"]), 0)).toEqual([]);
  });
});
