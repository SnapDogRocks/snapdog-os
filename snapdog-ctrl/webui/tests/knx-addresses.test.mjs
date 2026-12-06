import assert from "node:assert/strict";
import test from "node:test";
import { compactKnxValues, getConfiguredKnxCount, hasMixedKnxGroupAddresses } from "../src/lib/knx-addresses.ts";

test("device mode detects present global, zone, and client addresses including empty entries", () => {
  const global = { all_stop: null, role: "device" };
  const keys = ["all_stop"];
  assert.equal(hasMixedKnxGroupAddresses(global, keys, [{ knx: null }], []), false);
  for (const address of ["", "   ", "1/2/3"]) {
    assert.equal(hasMixedKnxGroupAddresses({ ...global, all_stop: address }, keys, [], []), true);
    assert.equal(hasMixedKnxGroupAddresses(global, keys, [{ knx: { play: address } }], []), true);
    assert.equal(hasMixedKnxGroupAddresses(global, keys, [], [{ knx: { mute: address } }]), true);
  }
});

test("editing another address does not silently remove empty entries", () => {
  const values = compactKnxValues({ play: "", mute: "1/2/3", stop: null });
  assert.deepEqual(values, { play: "", mute: "1/2/3" });
  assert.equal(getConfiguredKnxCount(values), 2);
  assert.deepEqual(compactKnxValues({ ...values, play: null }), { mute: "1/2/3" });
  assert.equal(compactKnxValues({ play: null, stop: undefined }), null);
});
