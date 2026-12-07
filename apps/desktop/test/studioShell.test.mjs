import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const appSource = readFileSync(new URL("../src/App.tsx", import.meta.url), "utf8");
const headerSource = readFileSync(new URL("../src/components/StudioHeader.tsx", import.meta.url), "utf8");
const homeSource = readFileSync(new URL("../src/components/HomeView.tsx", import.meta.url), "utf8");
const panelSource = readFileSync(new URL("../src/components/TransferPanel.tsx", import.meta.url), "utf8");
const themeSource = readFileSync(new URL("../src/styles/theme.css", import.meta.url), "utf8");
const workspaceCss = readFileSync(new URL("../src/styles/workspace.css", import.meta.url), "utf8");
const modulesSource = readFileSync(new URL("../src/studioModules.ts", import.meta.url), "utf8");

test("studio module registry separates core and extension modules without unimplemented placeholders", () => {
  assert.match(modulesSource, /STUDIO_MODULES/);
  assert.match(modulesSource, /group:\s*"core"/);
  assert.match(modulesSource, /group:\s*"extension"/);
  assert.match(modulesSource, /mode:\s*"remote"/);
  assert.doesNotMatch(modulesSource, /"bundles"/);
  assert.doesNotMatch(modulesSource, /"integrations"/);
});

test("macOS SplitView shell uses clean header tabs, extension popover, and collapsible inspector", () => {
  assert.match(appSource, /inspectorOpen/);
  assert.match(appSource, /is-inspector-collapsed/);
  assert.match(appSource, /pendingReceiveOffer\?\.transfer_id/);
  assert.match(appSource, /pendingPairingRequest\?\.request_id/);
  assert.doesNotMatch(appSource, /from "\.\/components\/Rail"/);
  assert.match(headerSource, /nd-top-tabs/);
  assert.match(headerSource, /onToggleInspector/);
  assert.match(headerSource, /折叠右侧接收面板/);
  assert.match(headerSource, /getModulesByGroup\("extension"\)/);
  assert.match(headerSource, /nd-ext-popover/);
  assert.match(workspaceCss, /border-inline-start:\s*1px solid var\(--nd-line-soft\)/);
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

test("home workspace orders target row, open drop area, inline timeline, and pill composer", () => {
  assert.match(homeSource, /nd-target-row/);
  assert.match(homeSource, /nd-drop-area/);
  assert.match(homeSource, /data-device-drop-id=\{device\.id\}/);
  assert.match(homeSource, /<TransferTimeline \/>/);
  assert.match(homeSource, /nd-composer/);
  assert.match(homeSource, /nd-composer-sep/);
  assert.match(homeSource, /nd-bundle-tray/);
  const codeIdx = homeSource.indexOf("nd-code-inline");
  const dropIdx = homeSource.indexOf("nd-drop-area");
  const timelineIdx = homeSource.indexOf("<TransferTimeline />");
  const bundleMountIdx = homeSource.indexOf("<BundleComposer ");
  const composerIdx = homeSource.indexOf('className="nd-composer"');
  assert.ok(codeIdx !== -1 && dropIdx !== -1 && codeIdx < dropIdx, "connection code drawer should sit directly under target bar above drop area");
  assert.ok(timelineIdx !== -1 && bundleMountIdx !== -1 && composerIdx !== -1 && timelineIdx < bundleMountIdx && bundleMountIdx < composerIdx, "bundle tray should sit directly above bottom composer after timeline");
});

test("right inspector exposes receive switch, channel switcher, rate presets, and relay privacy notice", () => {
  assert.match(panelSource, /nd-channel-cards/);
  assert.match(panelSource, /updateIrohReceiveMode/);
  assert.match(panelSource, /元数据对中继可见/);
  assert.match(panelSource, /saveSendLimit/);
  assert.match(panelSource, /setTextSnippetAutoCopy/);
  assert.match(panelSource, /updateOrganizeByDevice/);
  assert.match(panelSource, /nd-preset-row/);
});
