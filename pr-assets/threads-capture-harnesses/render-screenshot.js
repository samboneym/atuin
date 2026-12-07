// Usage: node render.js <text file> <title> <png>
const fs = require('fs');
const { chromium } = require('playwright');

const [textPath, title, png] = process.argv.slice(2);
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const body = esc(fs.readFileSync(textPath, 'utf8').replace(/\s+$/, ''))
  .split('\n')
  .map((line) => (line.startsWith('$ ') ? `<span class="cmd">${line}</span>` : line))
  .join('\n');

const html = `<!DOCTYPE html><html><head><meta charset="utf-8"><style>
  body { margin: 0; padding: 16px; background: #ffffff; font-family: -apple-system, "Segoe UI", sans-serif; }
  .frame { display: inline-block; border-radius: 8px; overflow: hidden; border: 1px solid #d0d7de; }
  .caption { background: #f6f8fa; color: #1f2328; padding: 10px 14px; font-size: 14px; border-bottom: 1px solid #d0d7de; }
  .caption b { font-weight: 600; }
  .caption code { font-family: "DejaVu Sans Mono", monospace; font-size: 13px; }
  pre { margin: 0; padding: 14px 16px; background: #1e2327; color: #e6edf3;
        font-family: "DejaVu Sans Mono", monospace; font-size: 13px; line-height: 1.45; }
  .cmd { color: #7ee787; }
</style></head><body><div class="frame">
  <div class="caption"><b>${esc(title)}</b><br>
    Config: <code>[threads] enabled = true, harnesses = ["codex"]</code>, with one Claude Code session on disk</div>
  <pre>${body}</pre>
</div></body></html>`;

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ deviceScaleFactor: 2, viewport: { width: 900, height: 400 } });
  await page.setContent(html);
  await page.locator('.frame').screenshot({ path: png });
  await browser.close();
})();
