const OWNER = "WeskNissenFOX";
const REPO = "petitplanet-resource-map";
const RAW = `https://raw.githubusercontent.com/${OWNER}/${REPO}/main`;
const MANIFEST = `${RAW}/update.json`;
// Prefer the README GitHub displays; fall back to the snapshot doc currently
// used by the repository. Only the Lanzou fields are taken from README.
const READMES = [`${RAW}/README.md`, `${RAW}/README_snapshot.md`];

function stripPrefix(pathname) {
  return pathname.startsWith("/petitplanet/") ? pathname.slice("/petitplanet".length) : pathname;
}

function extractLanzou(text) {
  const url = (text.match(/https?:\/\/(?:[A-Za-z0-9-]+\.)*lanzn\.com\/[A-Za-z0-9]+/i) || [""])[0];
  // Handles 密码:hgbq / 密码：`hgbq` / 提取码：hgbq. Lanzou passwords are
  // normally short alphanumeric strings.
  const passMatch = text.match(/(?:密码|提取码)\s*[:：]\s*`?([A-Za-z0-9]+)`?/i);
  return { url, pass: passMatch ? passMatch[1] : "" };
}

async function readmeLanzou() {
  for (const readme of READMES) {
    try {
      const resp = await fetch(readme, { cf: { cacheEverything: true, cacheTtl: 300 } });
      if (!resp.ok) continue;
      const found = extractLanzou(await resp.text());
      if (found.url || found.pass) return found;
    } catch (_) { /* try the next README */ }
  }
  return { url: "", pass: "" };
}

export default {
  async fetch(request) {
    const url = new URL(request.url);
    const path = stripPrefix(url.pathname);

    // Notification only: serve update.json, merged with Lanzou credentials
    // from GitHub's README. download_url stays on GitHub; this Worker never
    // proxies or hosts the ZIP.
    if (path === "/update.json") {
      const upstream = await fetch(MANIFEST, {
        cf: { cacheEverything: true, cacheTtl: 300 },
      });
      if (!upstream.ok) {
        return new Response("update manifest unavailable", { status: 502 });
      }
      const text = await upstream.text();
      let data;
      try { data = JSON.parse(text); }
      catch { return new Response(text, { headers: { "content-type": "application/json; charset=utf-8" } }); }

      const lanzou = await readmeLanzou();
      if (lanzou.url) data.lanzou_url = lanzou.url;
      if (lanzou.pass) data.lanzou_password = lanzou.pass;

      return new Response(JSON.stringify(data), {
        headers: {
          "content-type": "application/json; charset=utf-8",
          "cache-control": "public, max-age=300",
          "access-control-allow-origin": "*",
        },
      });
    }

    return new Response("Not found", { status: 404 });
  },
};
