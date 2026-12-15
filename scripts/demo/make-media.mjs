import { access, copyFile, mkdir, mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { constants } from 'node:fs';
import { createHash } from 'node:crypto';
import { spawn, spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const out = join(root, 'scripts/demo/out');
const media = join(root, 'docs/media');
const scratch = await mkdtemp(join(tmpdir(), 'clipora-media-'));
const candidates = [process.env.PROGRAMFILES && join(process.env.PROGRAMFILES, 'Google/Chrome/Application/chrome.exe'), process.env['PROGRAMFILES(X86)'] && join(process.env['PROGRAMFILES(X86)'], 'Google/Chrome/Application/chrome.exe'), process.env.PROGRAMFILES && join(process.env.PROGRAMFILES, 'Microsoft/Edge/Application/msedge.exe'), process.env['PROGRAMFILES(X86)'] && join(process.env['PROGRAMFILES(X86)'], 'Microsoft/Edge/Application/msedge.exe')].filter(Boolean);
let browser;
for (const candidate of candidates) { try { await access(candidate, constants.X_OK); browser = candidate; break; } catch {} }
if (!browser) throw new Error(`Chrome or Edge not found in standard Windows paths: ${candidates.join(', ')}`);
await mkdir(out, { recursive: true }); await mkdir(media, { recursive: true });
const screenshot = (url, filename, width, height, scale = 1, budget = 4000) => {
  const result = spawnSync(browser, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run', `--user-data-dir=${join(scratch, 'profile')}`, `--window-size=${Math.max(width, 500)},${height}`, `--force-device-scale-factor=${scale}`, `--virtual-time-budget=${budget}`, `--screenshot=${filename}`, url], { encoding: 'utf8', timeout: 60000 });
  if (result.error || result.status !== 0) throw new Error(`Screenshot failed for ${url}: ${result.error ?? result.stderr}`);
};
const sizes = [[480,300],[300,480],[640,360],[400,400],[560,315]];
const scenes = [
  `<div class="label">STUDIO / NOTES</div><h2>Make room for ideas.</h2><div class="code"><i>const</i> inspiration = {<br>&nbsp;&nbsp;capture: <b>'everything'</b>,<br>&nbsp;&nbsp;create: <b>'something new'</b><br>};<br><br><i>export default</i> inspiration;</div>`,
  `<div class="label">OVERVIEW</div><h2>Creative momentum</h2><div class="cards"><div><small>Projects</small><strong>24</strong></div><div><small>Ideas saved</small><strong>128</strong></div><div><small>This week</small><strong>+18%</strong></div></div><div class="chart">▂ ▃ ▅ ▄ ▆ ▅ ▇ ▆ █ ▇</div>`,
  `<div class="label">CONVERSATION</div><h2>Studio notes</h2><p class="bubble">Mira · The new palette looks wonderful.</p><p class="bubble alt">Noa · Let's keep exploring ✨</p><p class="bubble">Mira · Saving this for later!</p>`,
  `<div class="label">PLANNER</div><h2>Make space to create</h2><div class="calendar">MON　 TUE　 WED　 THU　 FRI<br><br> 01　　02　　03　　04　　05<br><br> 08　　09　　10　　11　　12<br><br> 15　　16　　17　　18　　19</div>`,
  `<div class="landscape"><div class="sun"></div><div class="mountain"></div><div class="landtext">SOMEWHERE IMAGINED<br><strong>Afterglow</strong></div></div>`,
  `<div class="label">TERMINAL</div><h2>Welcome back.</h2><div class="code"><b>~</b> create something<br><br>  ✓ ideas collected<br>  ✓ colors selected<br>  ✓ ready to begin<br><br><i>~</i> ▋</div>`,
  `<div class="label">DESIGN BOARD</div><h2>Little things, beautifully made.</h2><div class="design"><div>01<br><strong>Imagine</strong></div><div>02<br><strong>Explore</strong></div><div>03<br><strong>Create</strong></div></div>`,
  `<div class="label">WORKSHEET</div><h2>Project garden</h2><div class="sheet">NAME　　　 STATUS　　 IDEAS<br>Cloud　　　 Growing　　 12<br>Orbit　　　 Ready　　　 08<br>Bloom　　　 Exploring　 16<br>Horizon　　 Growing　　 05</div>`,
  `<div class="label">A PLACE TO WANDER</div><h2>Imaginary places</h2><div class="map"><span>✦</span><span>●</span><span>✦</span></div>`,
  `<div class="label">NOW PLAYING</div><div class="album">✦</div><h2>Violet afternoon</h2><p>Fictional Sounds · Dreamscape</p><div class="player">━━━━━━●━━━━━━<br>◀　　 ❚❚　　 ▶</div>`
];
const css = `*{box-sizing:border-box}body{margin:0;font-family:Segoe UI,Arial;background:linear-gradient(145deg,#241a43,#6253a5);color:#f6f3ff;padding:7%;overflow:hidden}.label{font-size:10px;letter-spacing:.25em;color:#c9bfff;font-weight:bold}h2{font-size:clamp(18px,5vw,32px);margin:12px 0 20px}p{font-size:12px;color:#ded8f8}.code,.sheet,.calendar{background:#211a38b8;border:1px solid #ffffff24;border-radius:12px;padding:16px;font:12px/1.8 Consolas,monospace;color:#d8cdfb}.code i{color:#e2a8ff}.code b{color:#9ee5d0}.cards,.design{display:flex;gap:8px}.cards div,.design div{flex:1;background:#ffffff1a;border:1px solid #ffffff20;border-radius:10px;padding:12px;min-width:0}.cards small{display:block;font-size:9px}.cards strong{display:block;font-size:22px;margin-top:8px}.chart{font-size:clamp(20px,8vw,48px);letter-spacing:.08em;color:#c7b4ff;white-space:nowrap}.bubble{background:#ffffff20;padding:12px;border-radius:14px;max-width:90%}.alt{margin-left:auto;background:#8970d4}.design div{height:100px;background:linear-gradient(135deg,#a18ad9,#51427d);font-size:12px}.design strong{display:block;margin-top:30px}.map{height:150px;border-radius:15px;background:repeating-linear-gradient(40deg,transparent 0 24px,#e8dcff25 25px 29px),repeating-linear-gradient(-30deg,#9b8cc2 0 34px,#d8cfff 35px 39px);display:flex;justify-content:space-around;align-items:center;color:#5f41ab;font-size:25px}.album{height:95px;width:95px;border-radius:14px;background:linear-gradient(145deg,#f3b2ce,#6c63b4);display:grid;place-items:center;font-size:42px;float:right}.player{line-height:2;color:#d6cafa}.landscape{position:absolute;inset:0;background:linear-gradient(#3a2b64,#c988a5 58%,#f2b38b)}.sun{position:absolute;top:20%;left:57%;width:20%;aspect-ratio:1;border-radius:50%;background:#ffe1c4;box-shadow:0 0 60px #ffd6c4}.mountain{position:absolute;inset:45% 0 0;background:linear-gradient(160deg,transparent 32%,#4a386f 33% 48%,transparent 49%),linear-gradient(200deg,transparent 35%,#342957 36%)}.landtext{position:absolute;bottom:10%;left:8%;font-size:10px;letter-spacing:.2em}.landtext strong{display:block;font-size:26px;letter-spacing:0}`;
for (let i=0;i<24;i++) {
  const [w,h] = sizes[i % sizes.length];
  const html = `<!doctype html><meta charset="utf-8"><style>${css} body{width:${w}px;height:${h}px;padding:${Math.round(w * 0.07)}px} h2{font-size:${Math.round(Math.min(32,w * 0.06))}px}.chart{font-size:${Math.round(w * 0.05)}px;letter-spacing:0}.code{line-height:1.45}.landscape{width:${w}px;height:${h}px;inset:auto;top:0;left:0}</style>${scenes[i % scenes.length]}`;
  const page = join(scratch, `scene-${i}.html`); await writeFile(page, html);
  const full = join(scratch, `scene-${i}.png`);
  screenshot(pathToFileURL(page).href, full, 1280, 1000);
  const crop = spawnSync('ffmpeg', ['-v','error','-y','-i',full,'-vf',`crop=${w}:${h}:0:0`, join(out, `demo-${String(i+1).padStart(2,'0')}.png`)], { encoding:'utf8', timeout:60000 });
  if (crop.error || crop.status !== 0) throw new Error(`Artwork crop failed: ${crop.error ?? crop.stderr}`);
}
console.log(`Generated 24 fictional images in ${out}; scratch: ${scratch}`);

let server;
const base = 'http://127.0.0.1:5181';
async function ready() {
  try { const response = await fetch(`${base}/demo.html`); return response.ok && (await response.text()).includes('/src/demo/main.tsx'); } catch { return false; }
}
try {
  if (!await ready()) {
    server = spawn(process.execPath, [join(root, 'node_modules/vite/bin/vite.js'), '--host', '127.0.0.1', '--port', '5181'], { cwd: root, stdio: 'ignore' });
    for (let attempt = 0; attempt < 80 && !await ready(); attempt++) await new Promise(resolve => setTimeout(resolve, 250));
    if (!await ready()) throw new Error('Demo server did not start on port 5181; the port may be occupied.');
  }
  const logo = await readFile(join(media, 'logo.svg'), 'utf8');
  const photos = [5, 2, 3, 7, 1].map((n, i) => `<div class="photo" style="transform:rotate(${[-5,3,-2,5,-4][i]}deg)"><img src="${pathToFileURL(join(out, `demo-${String(n).padStart(2,'0')}.png`)).href}"></div>`).join('');
  const banner = `<!doctype html><meta charset="utf-8"><style>*{box-sizing:border-box}body{margin:0;width:1280px;height:640px;overflow:hidden;background:radial-gradient(ellipse at 70% 15%,#584286 0,transparent 55%),linear-gradient(130deg,#171126,#312146 65%,#1c1935);font-family:Segoe UI,Arial;color:#fff}.head{display:flex;align-items:center;gap:22px;margin:58px 90px 0}.logo{width:82px;height:82px}.logo svg{width:100%;height:100%}h1{font-size:56px;letter-spacing:-2px;margin:0}.tag{margin:0 90px;font-size:32px;font-weight:600;letter-spacing:-.7px}.sub{margin:10px 90px;color:#d4cce9;font-size:20px}.rope{height:5px;background:#d9c5ae;position:absolute;left:82px;right:82px;top:342px;border-radius:50%;box-shadow:0 3px 8px #0009}.photos{display:flex;justify-content:center;gap:22px;position:absolute;top:325px;left:100px;right:100px}.photo{background:#f9f5f2;padding:9px 9px 26px;width:188px;height:145px;box-shadow:0 12px 24px #0008;border-radius:3px;position:relative}.photo:before{content:'';position:absolute;width:14px;height:32px;background:#c5a589;top:-13px;left:85px;border-radius:3px;box-shadow:0 2px 4px #0006}.photo img{width:100%;height:100%;object-fit:cover}.footer{position:absolute;bottom:42px;left:90px;color:#cabfe0;font-size:15px;letter-spacing:.12em}</style><div class="head"><div class="logo">${logo}</div><h1>Clipora</h1></div><p class="tag">Capture. Hang. Drag. Create.</p><p class="sub">Your clipboard, brought to life.</p><div class="rope"></div><div class="photos">${photos}</div><div class="footer">FREE · OPEN SOURCE · LOCAL-FIRST</div>`;
  const bannerPage = join(scratch, 'banner.html'); await writeFile(bannerPage, banner);
  screenshot(pathToFileURL(bannerPage).href, join(media, 'banner.png'), 1280, 640);
  const shots = [
    ['classic-mode.png','view=shelf&style=Classic&count=3&persist=1&backdrop=1',500,610,2],
    ['list-mode.png','view=shelf&style=List&count=3&persist=1&backdrop=1',500,200,2],
    ['clothesline-mode.png','view=shelf&style=Clothesline&count=3&persist=1&backdrop=1',500,590,2],
    ['clothesline-full.png','view=shelf&style=ClotheslineFull&count=24&persist=1&backdrop=1',1440,320,1],
    ['dark-theme.png','view=main&count=12&theme=dark',1100,720,1],
    ['light-theme.png','view=main&count=12&theme=light',1100,720,1],
    ['settings.png','view=settings&theme=light',1100,720,1],
    ['viewer.png','view=viewer&count=12&id=1&theme=dark',1100,720,1],
  ];
  for (const [name, query, w, h, scale] of shots) {
    const compact = ['classic-mode.png', 'list-mode.png', 'clothesline-mode.png'].includes(name);
    const target = compact ? join(scratch, name) : join(media, name);
    screenshot(`${base}/demo.html?${query}`, target, w, h, scale);
    if (compact) {
      const crop = spawnSync('ffmpeg', ['-v','error','-y','-i',target,'-vf',`crop=580:${h * 2}:0:0`,join(media,name)], { encoding:'utf8', timeout:60000 });
      if (crop.error || crop.status !== 0) throw new Error(`Compact crop failed: ${crop.error ?? crop.stderr}`);
    }
    console.log(`Rendered ${name}`);
  }
  if (!process.argv.includes('--gif-virtual')) {
    const title = 'Clipora demo recording';
    const url = `${base}/demo.html?view=shelf&style=ClotheslineFull&count=5&persist=1&backdrop=1&animate=1&arrive=5&recording=1`;
    const window = spawn(browser, [`--user-data-dir=${join(scratch, 'recording-profile')}`, '--no-first-run', '--disable-gpu', '--disable-direct-composition', '--disable-features=Translate', '--window-size=980,300', '--window-position=30,30', `--app=${url}`], { stdio: 'ignore' });
    try {
      await new Promise(resolve => setTimeout(resolve, 2500));
      const recording = join(scratch, 'recording.mkv');
      const capture = spawnSync('ffmpeg', ['-y', '-f', 'gdigrab', '-framerate', '30', '-draw_mouse', '0', '-i', `title=${title}`, '-t', '8', '-c:v', 'ffv1', recording], { encoding: 'utf8', timeout: 30000 });
      if (capture.error || capture.status !== 0) throw new Error(`Window recording failed: ${capture.error ?? capture.stderr}`);
      const candidate = join(scratch, 'candidate.gif');
      const gif = spawnSync('ffmpeg', ['-y','-i',recording,'-filter_complex','crop=iw-16:ih-48:8:40,fps=15,scale=960:-2:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse','-loop','0',candidate], { encoding:'utf8', timeout:120000 });
      if (gif.error || gif.status !== 0) throw new Error(`GIF conversion failed: ${gif.error ?? gif.stderr}`);
      for (const second of [1,3,5,7]) {
        const sample = spawnSync('ffmpeg', ['-v','error','-y','-ss',String(second),'-i',candidate,'-frames:v','1',join(scratch,`sample-${second}.png`)], { encoding:'utf8', timeout:30000 });
        if (sample.error || sample.status !== 0) throw new Error(`Frame extraction failed: ${sample.error ?? sample.stderr}`);
      }
      const distinct = spawnSync('ffmpeg', ['-i',candidate,'-vf','mpdecimate','-fps_mode','vfr','-f','null','-'], { encoding:'utf8', timeout:30000 });
      if (distinct.error || distinct.status !== 0) throw new Error(`Frame count failed: ${distinct.error ?? distinct.stderr}`);
      const summary = distinct.stderr.match(/frame=\s*\d+[^\r\n]*/g)?.at(-1) ?? '';
      const frames = Number(summary.match(/frame=\s*(\d+)/)?.[1] ?? 0);
      if (frames < 10) throw new Error(`Window recording is blank or static: mpdecimate retained ${frames} frames; inspect ${scratch}`);
      await copyFile(candidate, join(media, 'clipboard-workflow.gif'));
      console.log(`Real-time window recording complete. Samples in ${scratch}; mpdecimate: ${summary}`);
    } finally { window.kill(); }
  } else {
  const hashes = new Set();
  for (let frame = 0; frame < 72; frame++) {
    const file = join(scratch, `frame-${String(frame).padStart(3, '0')}.png`);
    screenshot(`${base}/demo.html?view=shelf&style=ClotheslineFull&count=3&persist=1&backdrop=1&animate=1`, file, 1440, 300, 1, 100 + frame * 50);
    hashes.add(createHash('sha256').update(await readFile(file)).digest('hex'));
  }
  if (hashes.size < 5) throw new Error(`Virtual-time frames did not advance reliably (${hashes.size} distinct frames); refusing to fabricate animation.`);
  const result = spawnSync('ffmpeg', ['-y', '-framerate', '15', '-i', join(scratch, 'frame-%03d.png'), '-filter_complex', 'scale=960:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse', '-loop', '0', join(media, 'clipboard-workflow.gif')], { encoding: 'utf8', timeout: 120000 });
  if (result.error || result.status !== 0) throw new Error(`ffmpeg failed: ${result.error ?? result.stderr}`);
  console.log(`Rendered clipboard-workflow.gif from ${hashes.size} distinct real UI frames.`);
  }
} finally { if (server) server.kill(); }
