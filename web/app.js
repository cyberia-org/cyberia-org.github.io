const FALLBACK_PROJECTS = [
  { id: 1, slug: "studio-kshitij", name: "Studio KSHITIJ", category: "Local Business", stack: "Rust + WASM + Canvas", summary: "Landing page with live acoustic visualizer, session estimator, and gallery.", live_url: "https://cyberia-org.github.io/studio-kshitij/", repo_url: "https://github.com/cyberia-org/studio-kshitij" },
  { id: 2, slug: "friedwala-durgapur", name: "Friedwala Durgapur", category: "Local Business", stack: "Rust + WASM", summary: "Mobile-first stall landing page with filterable menu and order estimator.", live_url: "https://cyberia-org.github.io/friedwala-durgapur/", repo_url: "https://github.com/cyberia-org/friedwala-durgapur" },
  { id: 3, slug: "11-11-bistro", name: "11:11 BISTRO", category: "Local Business", stack: "Rust + WASM", summary: "Bistro & cafe showcase with storefront photo, category tabs, and visit info.", live_url: "https://cyberia-org.github.io/11-11-bistro/", repo_url: "https://github.com/cyberia-org/11-11-bistro" },
  { id: 4, slug: "saffron-grill", name: "Saffron Grill", category: "Local Business", stack: "Rust + WASM", summary: "Multicuisine Mughlai restaurant page with tandoor/Indian/Chinese menu.", live_url: "https://cyberia-org.github.io/saffron-grill/", repo_url: "https://github.com/cyberia-org/saffron-grill" },
  { id: 5, slug: "health-in-a-cup", name: "Health In A Cup", category: "Local Business", stack: "Rust + WASM", summary: "Juice shop landing page with fresh juice/shake menu and Maps details.", live_url: "https://cyberia-org.github.io/health-in-a-cup/", repo_url: "https://github.com/cyberia-org/health-in-a-cup" },
  { id: 6, slug: "pillowdear", name: "PillowDear Portfolio", category: "Creator Web", stack: "Tailwind + HTMX + CSS3", summary: "Zero-CDN creator portfolio for @pillowdear with responsive layout.", live_url: "https://cyberia-org.github.io/pillowdear/", repo_url: "https://github.com/cyberia-org/pillowdear" },
  { id: 7, slug: "jinnytty", name: "Jinnytty Portfolio", category: "Creator Web", stack: "Tailwind + HTMX + CSS3", summary: "Zero-CDN creator portfolio for @jinnytty built for fast static delivery.", live_url: "https://cyberia-org.github.io/jinnytty/", repo_url: "https://github.com/cyberia-org/jinnytty" },
  { id: 8, slug: "iq-city-complex", name: "IQ City Complex", category: "Campus & Community", stack: "Rust + WASM", summary: "Apartment complex portal and 9-place IQ City campus directory.", live_url: "https://cyberia-org.github.io/iq-city-complex/", repo_url: "https://github.com/cyberia-org/iq-city-complex" },
  { id: 9, slug: "iq-city-facility-office", name: "IQ CITY FACILITY OFFICE", category: "Campus & Community", stack: "Rust + WASM", summary: "Facility management office page with resident services checklist.", live_url: "https://cyberia-org.github.io/iq-city-facility-office/", repo_url: "https://github.com/cyberia-org/iq-city-facility-office" },
  { id: 10, slug: "md7-iq-city", name: "Myrtle Dell Tower 7 (MD 7)", category: "Campus & Community", stack: "Rust + WASM", summary: "Residential tower landing page with campus guide and visit notes.", live_url: "https://cyberia-org.github.io/md7-iq-city/", repo_url: "https://github.com/cyberia-org/md7-iq-city" },
  { id: 11, slug: "iq-city-md-4", name: "MD4 (IQ City)", category: "Campus & Community", stack: "Rust + WASM", summary: "Apartment building landing page with tower guide and Maps details.", live_url: "https://cyberia-org.github.io/iq-city-md-4/", repo_url: "https://github.com/cyberia-org/iq-city-md-4" },
  { id: 12, slug: "iq-city-badminton-court", name: "IQ City Badminton Court", category: "Campus & Community", stack: "Rust + WASM", summary: "Badminton court page with live Rust+WASM 21-point BWF scoreboard.", live_url: "https://cyberia-org.github.io/iq-city-badminton-court/", repo_url: "https://github.com/cyberia-org/iq-city-badminton-court" },
  { id: 13, slug: "tinku-ambulance", name: "Tinku Ambulance Service", category: "Local Business", stack: "Rust + WASM", summary: "24-hour ambulance service page with transport checklist and helplines.", live_url: "https://cyberia-org.github.io/tinku-ambulance/", repo_url: "https://github.com/cyberia-org/tinku-ambulance" },
  { id: 14, slug: "rs-pharamaceuticals", name: "RS Pharmaceuticals", category: "Local Business", stack: "Rust + WASM", summary: "Pharmacy & chemist landing page with storefront photo and medicine checklist.", live_url: "https://cyberia-org.github.io/rs-pharamaceuticals/", repo_url: "https://github.com/cyberia-org/rs-pharamaceuticals" },
  { id: 15, slug: "rx-pharmacy", name: "RX Pharmacy", category: "Local Business", stack: "Rust + WASM", summary: "Pharmacy & chemist page at IQ City Road with storefront photo & delivery info.", live_url: "https://cyberia-org.github.io/rx-pharmacy/", repo_url: "https://github.com/cyberia-org/rx-pharmacy" },
  { id: 16, slug: "savoolii", name: "savoolii (@savoolii)", category: "Creator Web", stack: "Rust + WASM", summary: "Creator landing page for @savoolii (oolii gang) with VOD search, watchlist & daily quest.", live_url: "https://cyberia-org.github.io/savoolii/", repo_url: "https://github.com/cyberia-org/savoolii" },
  { id: 17, slug: "seckoohtv", name: "Charlyne (@seckoohtv)", category: "Creator Web", stack: "Rust + WASM", summary: "Creator landing page for Charlyne (@seckoohtv) with WoW VODs, queue & alt challenge.", live_url: "https://cyberia-org.github.io/seckoohtv/", repo_url: "https://github.com/cyberia-org/seckoohtv" },
  { id: 18, slug: "chiochompi", name: "Chio Chompi (@chiochompi)", category: "Creator Web", stack: "Rust + WASM", summary: "VTuber & animator landing page for @chiochompi with VODs, queue & dino prompts.", live_url: "https://cyberia-org.github.io/chiochompi/", repo_url: "https://github.com/cyberia-org/chiochompi" },
  { id: 19, slug: "lxwstxr", name: "LXWSTXR (@lxwstxr)", category: "Creator Web", stack: "Rust + WASM", summary: "Phonk & Brazilian funk producer page for @lxwstxr with setlist & BPM/pitch lab.", live_url: "https://cyberia-org.github.io/lxwstxr/", repo_url: "https://github.com/cyberia-org/lxwstxr" },
];

const FALLBACK_SERVICES = [
  { id: 1, title: "Web & Landing Page Engineering", summary: "Fast, mobile-first static sites with zero runtime bloat or external CDNs.", stack: "Rust/WASM · Tailwind · HTMX" },
  { id: 2, title: "Systems & Memory-Safe Software", summary: "Embedded and OS engineering, CLI utilities, and security-focused tooling.", stack: "Rust · Linux · Systems" },
  { id: 3, title: "Interactive & Real-Time Web Apps", summary: "Client-side engines compiled to WebAssembly with HTML5 Canvas rendering.", stack: "WebAssembly · Canvas · JS" },
  { id: 4, title: "CI/CD, TDD & Engineering Docs", summary: "Automated formatting, linting, unit tests, and SDD/SDLC/COCOMO II reports.", stack: "GitHub Actions · TDD · Docs" },
];

let wasm = null;
try {
  wasm = await import("./pkg/cyberia_wasm.js");
  await wasm.default();
} catch (e) {
  console.info("WASM unavailable, using fallback", e.message);
  wasm = null;
}

const getServices = () => (wasm ? JSON.parse(wasm.services_json()) : FALLBACK_SERVICES);
const getProjects = (cat) =>
  wasm
    ? JSON.parse(wasm.projects_json(cat))
    : FALLBACK_PROJECTS.filter((p) => cat === "All" || p.category === cat);

const countEl = document.getElementById("proj-count");
if (countEl) {
  countEl.textContent = String(wasm ? wasm.project_count() : FALLBACK_PROJECTS.length);
}

const servicesGrid = document.getElementById("services-grid");
if (servicesGrid) {
  servicesGrid.replaceChildren(
    ...getServices().map((s) => {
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

const cats = ["All", "Local Business", "Campus & Community", "Creator Web"];
let currentCat = "All";
const tabsEl = document.getElementById("work-tabs");
const workGrid = document.getElementById("work-grid");

function makeLink(href, label) {
  const a = document.createElement("a");
  a.href = href;
  a.target = "_blank";
  a.rel = "noopener";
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
    ...getProjects(currentCat).map((p) => {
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
