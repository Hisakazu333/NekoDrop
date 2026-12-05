import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const contextSource = readFileSync(new URL("../src/context/AppContext.tsx", import.meta.url), "utf8");
const inboxSource = readFileSync(new URL("../src/components/InboxDrawer.tsx", import.meta.url), "utf8");
const sidebarSource = readFileSync(new URL("../src/components/StudioHeader.tsx", import.meta.url), "utf8");
const settingsSource = readFileSync(new URL("../src/components/SettingsView.tsx", import.meta.url), "utf8");
const sendSource = readFileSync(new URL("../src/components/HomeView.tsx", import.meta.url), "utf8");
const composerSource = readFileSync(new URL("../src/context/composer.ts", import.meta.url), "utf8");
const bridgeSource = readFileSync(new URL("../src/context/bridge.ts", import.meta.url), "utf8");
const stylesSource = readFileSync(new URL("../src/styles/controls.css", import.meta.url), "utf8");
const helpersSource = readFileSync(new URL("../src/context/helpers.ts", import.meta.url), "utf8");

test("receive policy presents all supported options in the native segmented group", async () => {
  const { normalizeReceivePolicy } = await import("../src/context/helpers.ts");
  const segment = settingsSource.match(/aria-label="接收策略"[\s\S]*?<\/SegmentedControl>/)?.[0];
  assert.ok(segment, "there should be a receive policy control");
  const policies = [...segment.matchAll(/<SegmentedControlItem id="([^"]+)">/g)].map((match) => match[1]);
  assert.deepEqual(policies, ["always_ask", "auto_accept_trusted", "block_all"]);
  for (const policy of policies) assert.equal(normalizeReceivePolicy(policy), policy);
  assert.match(segment, /updateReceivePolicy\(next\)/);
  assert.match(stylesSource, /\.nd-segments\s*\{[^}]*display: inline-flex/);
});

test("inbox allow/deny actions carry distinct semantics", () => {
  assert.match(inboxSource, /respondLocalBridgePendingAction\(action, false\)/);
  assert.match(inboxSource, /respondLocalBridgePendingAction\(action, true\)/);
  assert.match(inboxSource, /importCurrentStagedBundle/);
  assert.match(inboxSource, /rollbackCurrentBundle/);
  assert.match(inboxSource, /deleteCurrentStagedBundle/);
});

test("send flow owns manual bundle creation instead of a separate bundle page", () => {
  assert.match(composerSource, /async function createManualBundleForSend\(\)/);
  assert.match(sendSource, /createManualBundleForSend/);
  assert.match(sendSource, /资料包/);
  assert.match(sendSource, /connectionCode/);
});

test("bundle and integration are not top-level navigation destinations", () => {
  const modeBlock = helpersSource.match(/type ComposerMode =[\s\S]+?;/);
  assert.ok(modeBlock, "ComposerMode should exist");
  assert.doesNotMatch(modeBlock[0], /"bundles"/);
  assert.doesNotMatch(modeBlock[0], /"integrations"/);
  assert.doesNotMatch(sidebarSource, /setMode\("bundles"\)/);
  assert.doesNotMatch(sidebarSource, /setMode\("integrations"\)/);
});

test("local bridge surface stays wired through the context", () => {
  const bridgeAssertions = bridgeSource;
  assert.match(bridgeSource, /const \[localBridgeStatus, setLocalBridgeStatus\]/);
  assert.match(bridgeAssertions, /invokeCommand<LocalBridgeRuntimeStatusDto>\("get_local_bridge_runtime_status"/);
  assert.match(bridgeAssertions, /invokeCommand<LocalBridgeAuthorizationListDto>\("list_local_bridge_authorizations"/);
  assert.match(bridgeAssertions, /"revoke_local_bridge_authorization"/);
  assert.match(bridgeAssertions, /invokeCommand<LocalBridgeAuthorizationListDto>\("prune_local_bridge_authorizations"/);
  assert.match(bridgeAssertions, /const \[localBridgeAuthorizationCode, setLocalBridgeAuthorizationCode\]/);
  assert.match(bridgeAssertions, /invokeCommand<LocalBridgeAuthorizationDto>\("confirm_local_bridge_authorization"/);
  assert.match(settingsSource, /runLocalBridgeSelfCheck/);
  assert.match(settingsSource, /revokeLocalBridgeAuthorization/);
  assert.match(settingsSource, /pruneLocalBridgeAuthorizations/);
  assert.match(settingsSource, /confirmLocalBridgeAuthorization/);
});
