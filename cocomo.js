const COMPONENTS = [
  { name: "c300-apps (no_std)", sloc: 1588 },
  { name: "c300-hal (no_std)", sloc: 717 },
  { name: "c300-kernel (no_std)", sloc: 714 },
  { name: "web (HTML/CSS/JS)", sloc: 424 },
  { name: "c300-sim (std CLI)", sloc: 139 },
  { name: "c300-ui (no_std)", sloc: 112 },
  { name: "c300-wasm (no_std wasm32)", sloc: 93 },
];

const PRIMARY_SLOC = 3787;

const scopeEl = document.getElementById("scope");
const sfEl = document.getElementById("sf");
const eafEl = document.getElementById("eaf");
const salaryEl = document.getElementById("salary");

function fmtMoney(n) {
  return "$" + Math.round(n).toLocaleString("en-US");
}

function update() {
  const ksloc = Number(scopeEl.value);
  const sfSum = Number(sfEl.value);
  const eaf = Number(eafEl.value);
  const salary = Math.max(1000, Number(salaryEl.value) || 120000);

  const B = 0.91 + 0.01 * sfSum;
  const effort = 2.94 * Math.pow(ksloc, B) * eaf;
  const tDev = 3.67 * Math.pow(effort, 0.28 + 0.2 * (B - 0.91));
  const staff = effort / tDev;
  const prod = (ksloc * 1000) / effort;
  const cost = effort * (salary / 12);
  const nomEffort = 2.94 * Math.pow(ksloc, 1.0997);

  document.getElementById("scope-val").textContent = `${ksloc.toFixed(3)} KSLOC`;
  document.getElementById("sf-val").textContent = `${sfSum.toFixed(2)} (B = ${B.toFixed(4)})`;
  document.getElementById("eaf-val").textContent = eaf.toFixed(4);
  document.getElementById("salary-val").textContent = fmtMoney(salary);

  document.getElementById("kpi-ksloc").textContent = `${ksloc.toFixed(3)} KSLOC`;
  document.getElementById("kpi-sloc-note").textContent = `${Math.round(ksloc * 1000).toLocaleString("en-US")} SLOC`;
  document.getElementById("kpi-effort").textContent = `${effort.toFixed(2)} PM`;
  document.getElementById("kpi-nom-note").textContent = `Nominal: ${nomEffort.toFixed(2)} PM`;
  document.getElementById("kpi-sched").textContent = `${tDev.toFixed(2)} mo`;
  document.getElementById("kpi-staff-note").textContent = `${staff.toFixed(2)} avg FTE`;
  document.getElementById("kpi-cost").textContent = fmtMoney(cost);
  document.getElementById("kpi-prod-note").textContent = `${prod.toFixed(1)} SLOC/PM`;

  const compEl = document.getElementById("components");
  compEl.innerHTML = COMPONENTS.map((c) => {
    const share = (c.sloc / PRIMARY_SLOC) * 100;
    const pm = effort * (c.sloc / PRIMARY_SLOC);
    return `
      <div style="margin-bottom: 0.65rem;">
        <div style="display:flex;justify-content:space-between;font-size:0.84rem;">
          <span><code>${c.name}</code></span>
          <span style="color:#9aa6b2;">${c.sloc} SLOC (${share.toFixed(1)}%) · ${pm.toFixed(2)} PM</span>
        </div>
        <div class="bar-wrap"><div class="bar-fill" style="width:${share.toFixed(1)}%"></div></div>
      </div>
    `;
  }).join("");
}

[scopeEl, sfEl, eafEl, salaryEl].forEach((el) => el.addEventListener("input", update));
update();
