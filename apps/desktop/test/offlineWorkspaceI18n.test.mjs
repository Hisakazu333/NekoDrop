import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { translate } from "../src/i18n/index.ts";

test("the remote workspace offline hint is localized and names the current app", () => {
  const source = readFileSync(new URL("../src/components/RemoteWorkspaceView.tsx", import.meta.url), "utf8");
  const key = source.match(/t\("(\{count\} 台已配对设备当前离线。[^"]+)", \{ count: offlineTrustedCount \}\)/)?.[1];
  assert.ok(key, "expected the offline workspace hint to use the translator");
  assert.equal(translate("zh-CN", key, { count: 2 }), "2 台已配对设备当前离线。请在目标电脑打开 NekoLattice。");
  assert.equal(translate("zh-TW", key, { count: 2 }), "2 台已配對裝置目前離線。請在目標電腦開啟 NekoLattice。");
  assert.equal(translate("en", key, { count: 2 }), "2 paired device(s) offline. Open NekoLattice on the peer.");
});
