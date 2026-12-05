import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const appSource = readFileSync(new URL("../src/App.tsx", import.meta.url), "utf8");
const headerSource = readFileSync(new URL("../src/components/StudioHeader.tsx", import.meta.url), "utf8");
const homeSource = readFileSync(new URL("../src/components/HomeView.tsx", import.meta.url), "utf8");
const panelSource = readFileSync(new URL("../src/components/TransferPanel.tsx", import.meta.url), "utf8");
const themeSource = readFileSync(new URL("../src/styles/theme.css", import.meta.url), "utf8");
const modulesSource = readFileSync(new URL("../src/studioModules.ts", import.meta.url), "utf8");

test("studio module registry separates core and extension modules without unimplemented placeholders", () => {
  assert.match(modulesSource, /STUDIO_MODULES/);
  assert.match(modulesSource, /group:\s*"core"/);
  assert.match(modulesSource, /group:\s*"extension"/);
  assert.match(modulesSource, /mode:\s*"remote"/);
  assert.doesNotMatch(modulesSource, /"bundles"/);
  assert.doesNotMatch(modulesSource, /"integrations"/);
});

test("dual-column studio shell hosts top pill navigation, extension popover, and collapsible inspector", () => {
  assert.match(appSource, /inspectorOpen/);
  assert.match(appSource, /is-inspector-collapsed/);
  assert.match(appSource, /pendingReceiveOffer\?\.transfer_id/);
  assert.match(appSource, /pendingPairingRequest\?\.request_id/);
  assert.doesNotMatch(appSource, /from "\.\/components\/Rail"/);
  assert.match(headerSource, /onToggleInspector/);
  assert.match(headerSource, /折叠右侧接收面板/);
  assert.match(headerSource, /getModulesByGroup\("extension"\)/);
  assert.match(headerSource, /nd-ext-popover/);
});

test("theme tokens follow Apple-inspired light and dark palette without AI radar templates", () => {
  assert.match(themeSource, /--color-background:\s*#fcfcfc/);
  assert.match(themeSource, /--color-surface:\s*#e9ebef/);
  assert.match(themeSource, /--color-background:\s*#030303/);
  assert.match(themeSource, /--color-surface:\s*#1a1d23/);
  assert.match(themeSource, /--color-error:\s*#ff3b30/);
  assert.match(themeSource, /--color-error:\s*#ff453a/);
  assert.doesNotMatch(homeSource, /nd-stage-rings/);
});

test("home workspace orders drop well, device cards, inline timeline, and pill bottom bar", () => {
  assert.match(homeSource, /nd-drop-well/);
  assert.match(homeSource, /nd-device-card/);
  assert.match(homeSource, /data-device-drop-id=\{device\.id\}/);
  assert.match(homeSource, /<TransferTimeline \/>/);
  assert.match(homeSource, /nd-bottom-bar/);
});

test("right inspector exposes channel switcher, rate limit slider, switches, and receive well", () => {
  assert.match(panelSource, /nd-channel-cards/);
  assert.match(panelSource, /updateIrohReceiveMode/);
  assert.match(panelSource, /元数据对中继可见/);
  assert.match(panelSource, /nd-slider-wrap/);
  assert.match(panelSource, /saveSendLimit/);
  assert.match(panelSource, /setTextSnippetAutoCopy/);
  assert.match(panelSource, /updateOrganizeByDevice/);
  assert.match(panelSource, /nd-receive-well/);
});
