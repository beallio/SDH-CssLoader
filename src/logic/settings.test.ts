import assert from "node:assert/strict";
import test from "node:test";
import { parseBooleanSetting } from "./settings.ts";

test("parseBooleanSetting handles empty, truthy, falsy, and unexpected values", () => {
  assert.equal(parseBooleanSetting("", true), true);
  assert.equal(parseBooleanSetting("", false), false);
  assert.equal(parseBooleanSetting("   ", true), true);
  assert.equal(parseBooleanSetting("   ", false), false);

  assert.equal(parseBooleanSetting("1", false), true);
  assert.equal(parseBooleanSetting("true", false), true);
  assert.equal(parseBooleanSetting("TRUE", false), true);
  assert.equal(parseBooleanSetting(" True ", false), true);

  assert.equal(parseBooleanSetting("0", true), false);
  assert.equal(parseBooleanSetting("false", true), false);
  assert.equal(parseBooleanSetting("FALSE", true), false);
  assert.equal(parseBooleanSetting(" False ", true), false);

  assert.equal(parseBooleanSetting("invalid", true), true);
  assert.equal(parseBooleanSetting("invalid", false), false);
  assert.equal(parseBooleanSetting("2", true), true);
  assert.equal(parseBooleanSetting("yes", false), false);
});
