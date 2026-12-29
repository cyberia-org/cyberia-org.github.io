let wasm;
try {
  wasm = await import("./pkg/cyberia_wasm.js");
  await wasm.default();
} catch (err) {
  console.error("Rust + WASM bundle failed to load:", err);
  throw err;
}

const syncScreenTier = () => {
  document.documentElement.dataset.screen = wasm.viewport_tier(window.innerWidth);
};
syncScreenTier();
window.addEventListener("resize", syncScreenTier);

const countEl = document.getElementById("proj-count");
if (countEl) {
  countEl.textContent = String(wasm.project_count());
}

const servicesGrid = document.getElementById("services-grid");
if (servicesGrid) {
  servicesGrid.replaceChildren(
    ...JSON.parse(wasm.services_json()).map((s) => {
      const card = document.createElement("article");
      card.className = "card";
      const row = document.createElement("div");
      row.className = "meta-row";
      const h3 = document.createElement("h3");
      h3.textContent = s.title;
      const pill = document.createElement("span");
      pill.className = "pill";
      pill.textContent = s.stack;
      row.append(h3, pill);
      const p = document.createElement("p");
      p.textContent = s.summary;
      card.append(row, p);
      return card;
    })
  );
}

const cats = JSON.parse(wasm.categories_json());
let currentCat = cats[0] || "All";
const tabsEl = document.getElementById("work-tabs");
const workGrid = document.getElementById("work-grid");

function makeLink(href, label) {
  const a = document.createElement("a");
  const safeHref = /^https?:\/\//i.test(String(href || "").trim()) ? href : "#";
  a.href = safeHref;
  a.target = "_blank";
  a.rel = "noopener noreferrer";
  a.textContent = label;
  return a;
}

function renderWork() {
  if (!tabsEl || !workGrid) return;
  tabsEl.replaceChildren(
    ...cats.map((c) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = c;
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", String(c === currentCat));
      b.onclick = () => {
        currentCat = c;
        renderWork();
      };
      return b;
    })
  );
  workGrid.replaceChildren(
    ...JSON.parse(wasm.projects_json(currentCat)).map((p) => {
      const card = document.createElement("article");
      card.className = "card";
      const row = document.createElement("div");
      row.className = "meta-row";
      const h3 = document.createElement("h3");
      h3.textContent = p.name;
      const pill = document.createElement("span");
      pill.className = "pill";
      pill.textContent = p.stack;
      row.append(h3, pill);
      const desc = document.createElement("p");
      desc.textContent = p.summary;
      const links = document.createElement("div");
      links.className = "links";
      links.append(makeLink(p.live_url, "Live Site →"), makeLink(p.repo_url, "Source"));
      card.append(row, desc, links);
      return card;
    })
  );
}

renderWork();
