import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { EN_DICT } from "../src/i18n/en.ts";
import { ZH_TW_DICT } from "../src/i18n/zhTW.ts";
import {
  LOCALE_OPTIONS,
  LOCALE_STORAGE_KEY,
  readInitialLocale,
  translate,
  writeLocale
} from "../src/i18n/index.ts";

const headerSource = readFileSync(new URL("../src/components/StudioHeader.tsx", import.meta.url), "utf8");
const settingsSource = readFileSync(new URL("../src/components/SettingsView.tsx", import.meta.url), "utf8");

test("i18n dictionaries for zh-TW and en share exact non-empty key sets", () => {
  const twKeys = Object.keys(ZH_TW_DICT).sort();
  const enKeys = Object.keys(EN_DICT).sort();
  assert.deepEqual(twKeys, enKeys);
  assert.ok(twKeys.length > 200);
  for (const key of twKeys) {
    assert.ok(ZH_TW_DICT[key].trim().length > 0, `zh-TW missing text for ${key}`);
    assert.ok(EN_DICT[key].trim().length > 0, `en missing text for ${key}`);
  }
});

test("translate supports zh-CN, zh-TW, en and variable interpolation", () => {
  assert.equal(translate("zh-CN", "发送给 {name}", { name: "MacBook" }), "发送给 MacBook");
  assert.equal(translate("zh-TW", "发送给 {name}", { name: "MacBook" }), "傳送給 MacBook");
  assert.equal(translate("en", "发送给 {name}", { name: "MacBook" }), "Send to MacBook");
  assert.equal(translate("en", "拖放文件或文件夹"), "Drop files or folders");
  assert.equal(translate("zh-TW", "拖放文件或文件夹"), "拖放檔案或資料夾");
});

test("readInitialLocale respects stored locale and falls back to navigator.language", () => {
  const store = new Map();
  const prevStorage = globalThis.localStorage;
  const prevWindow = globalThis.window;
  globalThis.localStorage = {
    getItem: (k) => store.get(k) ?? null,
    setItem: (k, v) => store.set(k, String(v)),
    removeItem: (k) => store.delete(k)
  };
  globalThis.window = { localStorage: globalThis.localStorage, navigator: { language: "en-US" } };

  assert.equal(readInitialLocale(), "en");
  globalThis.window.navigator = { language: "zh-TW" };
  assert.equal(readInitialLocale(), "zh-TW");
  store.set(LOCALE_STORAGE_KEY, "zh-CN");
  assert.equal(readInitialLocale(), "zh-CN");

  if (prevStorage === undefined) delete globalThis.localStorage;
  else globalThis.localStorage = prevStorage;
  if (prevWindow === undefined) delete globalThis.window;
  else globalThis.window = prevWindow;
});

test("header and settings expose zh-CN, zh-TW, and en language switching", () => {
  assert.deepEqual(LOCALE_OPTIONS.map((item) => item.id), ["zh-CN", "zh-TW", "en"]);
  assert.match(headerSource, /LOCALE_OPTIONS/);
  assert.match(headerSource, /setLocale\(option\.id\)/);
  for (const id of ["zh-CN", "zh-TW", "en"]) {
    assert.match(settingsSource, new RegExp(`<SegmentedControlItem id="${id}">`));
  }
  assert.match(settingsSource, /setLocale\(next\)/);
});

test("readInitialLocale falls back to the first supported OS preference when storage is blocked", (t) => {
  const previous = Object.getOwnPropertyDescriptor(globalThis, "window");
  t.after(() => {
    if (previous) Object.defineProperty(globalThis, "window", previous);
    else delete globalThis.window;
  });
  Object.defineProperty(globalThis, "window", {
    configurable: true,
    value: {
      get localStorage() { throw new Error("storage unavailable"); },
      navigator: { language: "ja-JP", languages: ["ja-JP", "zh-HK", "en-US"] }
    }
  });
  assert.equal(readInitialLocale(), "zh-TW");
});

test("writeLocale updates the document language even when storage is blocked", (t) => {
  for (const property of ["window", "document"]) {
    const previous = Object.getOwnPropertyDescriptor(globalThis, property);
    t.after(() => {
      if (previous) Object.defineProperty(globalThis, property, previous);
      else delete globalThis[property];
    });
  }
  Object.defineProperty(globalThis, "window", {
    configurable: true,
    value: { localStorage: { setItem() { throw new Error("storage unavailable"); } } }
  });
  Object.defineProperty(globalThis, "document", {
    configurable: true,
    value: { documentElement: { lang: "zh-CN" } }
  });
  writeLocale("zh-TW");
  assert.equal(globalThis.document.documentElement.lang, "zh-TW");
});
