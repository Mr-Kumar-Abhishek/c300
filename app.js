const LCD_W = 98;
const LCD_H = 64;
const PAD = 2;
const SCALE = 3;

const canvas = document.getElementById("lcd");
const ctx = canvas.getContext("2d");
const statusEl = document.getElementById("status");

let wasm = null;

function blitFramebuffer(bytes, backlightOn, contrast) {
  const bg = backlightOn ? "#9bbc0f" : "#6f8814";
  const alpha = 0.45 + (Math.min(15, Math.max(0, contrast)) / 15) * 0.55;
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, (LCD_W + PAD * 2) * SCALE, (LCD_H + PAD * 2) * SCALE);
  ctx.fillStyle = `rgba(15, 56, 15, ${alpha.toFixed(2)})`;

  for (let y = 0; y < LCD_H; y++) {
    for (let x = 0; x < LCD_W; x++) {
      const bitIndex = y * LCD_W + x;
      const byteIdx = bitIndex >> 3;
      const bitMask = 1 << (7 - (bitIndex & 7));
      if ((bytes[byteIdx] & bitMask) !== 0) {
        ctx.fillRect((x + PAD) * SCALE, (y + PAD) * SCALE, SCALE, SCALE);
      }
    }
  }
}

function renderFallback(msg) {
  ctx.fillStyle = "#9bbc0f";
  ctx.fillRect(0, 0, (LCD_W + PAD * 2) * SCALE, (LCD_H + PAD * 2) * SCALE);
  ctx.fillStyle = "#0f380f";
  ctx.strokeStyle = "#0f380f";
  ctx.lineWidth = 3;
  ctx.strokeRect(6, 6, (LCD_W + PAD * 2) * SCALE - 12, (LCD_H + PAD * 2) * SCALE - 12);
  ctx.font = "bold 18px monospace";
  ctx.fillText("MOTOROLA C300", 60, 74);
  ctx.font = "14px monospace";
  ctx.fillText("Rust no_std OS", 74, 106);
  ctx.fillText(msg, 46, 146);
}

function refreshWasm() {
  if (!wasm) return;
  const ptr = wasm.c300_fb_ptr();
  const len = wasm.c300_fb_len();
  const mem = new Uint8Array(wasm.memory.buffer, ptr, len);
  const backlight = wasm.c300_backlight() !== 0;
  const contrast = wasm.c300_contrast();
  blitFramebuffer(mem, backlight, contrast);
}

function pressKey(code) {
  if (!wasm) return;
  wasm.c300_key(code, 0);
  refreshWasm();
}

async function boot() {
  try {
    const resp = await fetch("pkg/c300_wasm.wasm");
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    let instance;
    if (WebAssembly.instantiateStreaming) {
      try {
        ({ instance } = await WebAssembly.instantiateStreaming(resp.clone(), {}));
      } catch {
        const buf = await resp.arrayBuffer();
        ({ instance } = await WebAssembly.instantiate(buf, {}));
      }
    } else {
      const buf = await resp.arrayBuffer();
      ({ instance } = await WebAssembly.instantiate(buf, {}));
    }
    wasm = instance.exports;
    wasm.c300_init();
    refreshWasm();
    statusEl.textContent = "WASM OS Running (98×64 no_std)";
    setInterval(() => {
      wasm.c300_tick();
      refreshWasm();
    }, 1000);
  } catch (err) {
    statusEl.textContent = "WASM bundle pending CI build";
    renderFallback("Build WASM via CI");
    console.warn("c300_wasm.wasm not loaded:", err);
  }
}

document.querySelectorAll("[data-key]").forEach((btn) => {
  btn.addEventListener("click", () => pressKey(Number(btn.dataset.key)));
});

const KEYBOARD_MAP = {
  "0": 0, "1": 1, "2": 2, "3": 3, "4": 4,
  "5": 5, "6": 6, "7": 7, "8": 8, "9": 9,
  "*": 10, "#": 11,
  "m": 12, "M": 12, "Enter": 12,
  "q": 13, "Q": 13,
  "e": 14, "E": 14,
  "w": 15, "W": 15, "ArrowUp": 15,
  "s": 16, "S": 16, "ArrowDown": 16,
  "a": 17, "A": 17, "ArrowLeft": 17,
  "d": 18, "D": 18, "ArrowRight": 18,
  "c": 19, "C": 19,
  "x": 20, "X": 20, "Escape": 20,
  "b": 21, "B": 21, "Backspace": 21,
};

window.addEventListener("keydown", (ev) => {
  if (ev.key in KEYBOARD_MAP) {
    ev.preventDefault();
    pressKey(KEYBOARD_MAP[ev.key]);
  }
});

boot();
