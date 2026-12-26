//! Core portfolio, services, and organization metadata for cyberia-org.

pub const ORG_NAME: &str = "cyberia-org";
pub const TAGLINE: &str = "Independent Software & Web Development Organization";
pub const GITHUB_URL: &str = "https://github.com/cyberia-org";
pub const MAINTAINER: &str = "@Mr-Kumar-Abhishek";
pub const MAINTAINER_URL: &str = "https://mr-kumar-abhishek.github.io/";

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub id: u32,
    pub slug: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub stack: &'static str,
    pub summary: &'static str,
    pub live_url: &'static str,
    pub repo_url: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Service {
    pub id: u32,
    pub title: &'static str,
    pub summary: &'static str,
    pub stack: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        id: 1,
        slug: "studio-kshitij",
        name: "Studio KSHITIJ",
        category: "Local Business",
        stack: "Rust + WASM + Canvas",
        summary: "Landing page with live acoustic visualizer, session estimator, and gallery.",
        live_url: "https://cyberia-org.github.io/studio-kshitij/",
        repo_url: "https://github.com/cyberia-org/studio-kshitij",
    },
    Project {
        id: 2,
        slug: "friedwala-durgapur",
        name: "Friedwala Durgapur",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Mobile-first stall landing page with filterable menu and order estimator.",
        live_url: "https://cyberia-org.github.io/friedwala-durgapur/",
        repo_url: "https://github.com/cyberia-org/friedwala-durgapur",
    },
    Project {
        id: 3,
        slug: "11-11-bistro",
        name: "11:11 BISTRO",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Bistro & cafe showcase with storefront photo, category tabs, and visit info.",
        live_url: "https://cyberia-org.github.io/11-11-bistro/",
        repo_url: "https://github.com/cyberia-org/11-11-bistro",
    },
    Project {
        id: 4,
        slug: "saffron-grill",
        name: "Saffron Grill",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Multicuisine Mughlai restaurant page with tandoor/Indian/Chinese menu.",
        live_url: "https://cyberia-org.github.io/saffron-grill/",
        repo_url: "https://github.com/cyberia-org/saffron-grill",
    },
    Project {
        id: 5,
        slug: "health-in-a-cup",
        name: "Health In A Cup",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Juice shop landing page with fresh juice/shake menu and Maps details.",
        live_url: "https://cyberia-org.github.io/health-in-a-cup/",
        repo_url: "https://github.com/cyberia-org/health-in-a-cup",
    },
    Project {
        id: 6,
        slug: "pillowdear",
        name: "PillowDear Portfolio",
        category: "Creator Web",
        stack: "Tailwind + HTMX + CSS3",
        summary: "Zero-CDN creator portfolio for @pillowdear with responsive layout.",
        live_url: "https://cyberia-org.github.io/pillowdear/",
        repo_url: "https://github.com/cyberia-org/pillowdear",
    },
    Project {
        id: 7,
        slug: "jinnytty",
        name: "Jinnytty Portfolio",
        category: "Creator Web",
        stack: "Tailwind + HTMX + CSS3",
        summary: "Zero-CDN creator portfolio for @jinnytty built for fast static delivery.",
        live_url: "https://cyberia-org.github.io/jinnytty/",
        repo_url: "https://github.com/cyberia-org/jinnytty",
    },
    Project {
        id: 8,
        slug: "iq-city-complex",
        name: "IQ City Complex",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "Apartment complex portal and 9-place IQ City campus directory.",
        live_url: "https://cyberia-org.github.io/iq-city-complex/",
        repo_url: "https://github.com/cyberia-org/iq-city-complex",
    },
    Project {
        id: 9,
        slug: "iq-city-facility-office",
        name: "IQ CITY FACILITY OFFICE",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "Facility management office page with resident services checklist.",
        live_url: "https://cyberia-org.github.io/iq-city-facility-office/",
        repo_url: "https://github.com/cyberia-org/iq-city-facility-office",
    },
    Project {
        id: 10,
        slug: "md7-iq-city",
        name: "Myrtle Dell Tower 7 (MD 7)",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "Residential tower landing page with campus guide and visit notes.",
        live_url: "https://cyberia-org.github.io/md7-iq-city/",
        repo_url: "https://github.com/cyberia-org/md7-iq-city",
    },
    Project {
        id: 11,
        slug: "iq-city-md-4",
        name: "MD4 (IQ City)",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "Apartment building landing page with tower guide and Maps details.",
        live_url: "https://cyberia-org.github.io/iq-city-md-4/",
        repo_url: "https://github.com/cyberia-org/iq-city-md-4",
    },
    Project {
        id: 12,
        slug: "iq-city-badminton-court",
        name: "IQ City Badminton Court",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "Badminton court page with live Rust+WASM 21-point BWF scoreboard.",
        live_url: "https://cyberia-org.github.io/iq-city-badminton-court/",
        repo_url: "https://github.com/cyberia-org/iq-city-badminton-court",
    },
    Project {
        id: 13,
        slug: "tinku-ambulance",
        name: "Tinku Ambulance Service",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "24-hour ambulance service page with transport checklist and helplines.",
        live_url: "https://cyberia-org.github.io/tinku-ambulance/",
        repo_url: "https://github.com/cyberia-org/tinku-ambulance",
    },
    Project {
        id: 14,
        slug: "rs-pharamaceuticals",
        name: "RS Pharmaceuticals",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Pharmacy & chemist landing page with storefront photo and medicine checklist.",
        live_url: "https://cyberia-org.github.io/rs-pharamaceuticals/",
        repo_url: "https://github.com/cyberia-org/rs-pharamaceuticals",
    },
    Project {
        id: 15,
        slug: "rx-pharmacy",
        name: "RX Pharmacy",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Pharmacy & chemist page at IQ City Road with storefront photo & delivery info.",
        live_url: "https://cyberia-org.github.io/rx-pharmacy/",
        repo_url: "https://github.com/cyberia-org/rx-pharmacy",
    },
    Project {
        id: 16,
        slug: "savoolii",
        name: "savoolii (@savoolii)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Creator landing page for @savoolii (oolii gang) with VOD search, watchlist & daily quest.",
        live_url: "https://cyberia-org.github.io/savoolii/",
        repo_url: "https://github.com/cyberia-org/savoolii",
    },
    Project {
        id: 17,
        slug: "seckoohtv",
        name: "Charlyne (@seckoohtv)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Creator landing page for Charlyne (@seckoohtv) with WoW VODs, queue & alt challenge.",
        live_url: "https://cyberia-org.github.io/seckoohtv/",
        repo_url: "https://github.com/cyberia-org/seckoohtv",
    },
    Project {
        id: 18,
        slug: "chiochompi",
        name: "Chio Chompi (@chiochompi)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "VTuber & animator landing page for @chiochompi with VODs, queue & dino prompts.",
        live_url: "https://cyberia-org.github.io/chiochompi/",
        repo_url: "https://github.com/cyberia-org/chiochompi",
    },
    Project {
        id: 19,
        slug: "lxwstxr",
        name: "LXWSTXR (@lxwstxr)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Phonk & Brazilian funk producer page for @lxwstxr with setlist & BPM/pitch lab.",
        live_url: "https://cyberia-org.github.io/lxwstxr/",
        repo_url: "https://github.com/cyberia-org/lxwstxr",
    },
    Project {
        id: 20,
        slug: "e-medicine-world",
        name: "E-Medicine World",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Pharmacy & chemist page at Shop 7 & 8, Shovapur, Mohunbagan Ave with visit checklist.",
        live_url: "https://cyberia-org.github.io/e-medicine-world/",
        repo_url: "https://github.com/cyberia-org/e-medicine-world",
    },
    Project {
        id: 21,
        slug: "mahua-bagan-kali-mandir",
        name: "Mahua Bagan Kali Mandir",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Hindu temple page at H8FJ+VJR, B-Zone, Durgapur with sanctum photo & darshan guide.",
        live_url: "https://cyberia-org.github.io/mahua-bagan-kali-mandir/",
        repo_url: "https://github.com/cyberia-org/mahua-bagan-kali-mandir",
    },
    Project {
        id: 22,
        slug: "mondal-book-house",
        name: "Mondal Book House",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Medical book store page at Mohunbagan Ave, B-Zone, Durgapur with reading-list builder.",
        live_url: "https://cyberia-org.github.io/mondal-book-house/",
        repo_url: "https://github.com/cyberia-org/mondal-book-house",
    },
    Project {
        id: 23,
        slug: "kcd-dada-bhai-hotel",
        name: "KCD (Dada Bhai Hotel)",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Cafe & eatery page at H8FM+R4J, B-Zone, Durgapur with Street View storefront & menu planner.",
        live_url: "https://cyberia-org.github.io/kcd-dada-bhai-hotel/",
        repo_url: "https://github.com/cyberia-org/kcd-dada-bhai-hotel",
    },
    Project {
        id: 24,
        slug: "chemquest-durgapur",
        name: "Chemquest (Supratim Sir)",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Chemistry coaching page at IQ City, MC2 2B, Durgapur for Boards, JEE & NEET UG.",
        live_url: "https://cyberia-org.github.io/chemquest-durgapur/",
        repo_url: "https://github.com/cyberia-org/chemquest-durgapur",
    },
    Project {
        id: 25,
        slug: "durgapur-water-treatment-plant",
        name: "Durgapur Water Treatment Plant",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "Municipal water treatment facility at H87P+WG, B-Zone with satellite aerial view & stages.",
        live_url: "https://cyberia-org.github.io/durgapur-water-treatment-plant/",
        repo_url: "https://github.com/cyberia-org/durgapur-water-treatment-plant",
    },
    Project {
        id: 26,
        slug: "dsp-disposal-plant",
        name: "DSP Disposal Plant",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "Civic disposal facility page at H87P+HGC, B-Zone with bridge site photo & process modules.",
        live_url: "https://cyberia-org.github.io/dsp-disposal-plant/",
        repo_url: "https://github.com/cyberia-org/dsp-disposal-plant",
    },
    Project {
        id: 27,
        slug: "iq-city-print-hub",
        name: "IQ City Print Hub",
        category: "Local Business",
        stack: "Rust + WASM",
        summary: "Campus print & document hub on Mohunbagan Ave, Durgapur (6 AM–2 AM) with job checklist.",
        live_url: "https://cyberia-org.github.io/iq-city-print-hub/",
        repo_url: "https://github.com/cyberia-org/iq-city-print-hub",
    },
    Project {
        id: 28,
        slug: "bijra-high-school",
        name: "Bijra High School",
        category: "Campus & Community",
        stack: "Rust + WASM",
        summary: "High school page at H8JW+GX4, Bijra Mahali Para Rd near IQ City Hospital with campus guide.",
        live_url: "https://cyberia-org.github.io/bijra-high-school/",
        repo_url: "https://github.com/cyberia-org/bijra-high-school",
    },
    Project {
        id: 29,
        slug: "isekaijapanese",
        name: "Isekai Japanese School",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Certified Japanese Teacher Vtuber (@IsekaiJapanese) hub with lesson filter & WASM mini-quiz.",
        live_url: "https://cyberia-org.github.io/isekaijapanese/",
        repo_url: "https://github.com/cyberia-org/isekaijapanese",
    },
    Project {
        id: 30,
        slug: "squchanvt",
        name: "SquChanVT (@SquChanVT)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Space Cat VTuber & illustrator landing page for @SquChanVT with VOD filter, watchlist & Space Cat log.",
        live_url: "https://cyberia-org.github.io/squchanvt/",
        repo_url: "https://github.com/cyberia-org/squchanvt",
    },
    Project {
        id: 31,
        slug: "yuy-ix",
        name: "YUY (@YUY_IX)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Part-time angel VTuber landing page for @YUY_IX with VOD filter, watchlist & angel contracts.",
        live_url: "https://cyberia-org.github.io/yuy-ix/",
        repo_url: "https://github.com/cyberia-org/yuy-ix",
    },
    Project {
        id: 32,
        slug: "embr",
        name: "Embr (@Embr)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Survival & crafting guide creator page for @Embr with Zomboid VOD filter, watchlist & challenges.",
        live_url: "https://cyberia-org.github.io/embr/",
        repo_url: "https://github.com/cyberia-org/embr",
    },
    Project {
        id: 33,
        slug: "nahyunworld0",
        name: "Nahyunworld (@nahyunworld0)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Nurse & IRL travel streamer page for @nahyunworld0 with clips filter, watchlist & IRL prompts.",
        live_url: "https://cyberia-org.github.io/nahyunworld0/",
        repo_url: "https://github.com/cyberia-org/nahyunworld0",
    },
    Project {
        id: 34,
        slug: "shabeltonya",
        name: "Shabel Tonya (@ShabelTonya)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Smilodon virtual singer page for @ShabelTonya (FTW ChromaSHIFT) with karaoke, VODs & encore log.",
        live_url: "https://cyberia-org.github.io/shabeltonya/",
        repo_url: "https://github.com/cyberia-org/shabeltonya",
    },
    Project {
        id: 35,
        slug: "matarakan",
        name: "Matara Kan (@MataraKan)",
        category: "Creator Web",
        stack: "Rust + WASM",
        summary: "Momo Assembly landing page for @MataraKan with VOD filter, watchlist & Momo directives.",
        live_url: "https://cyberia-org.github.io/matarakan/",
        repo_url: "https://github.com/cyberia-org/matarakan",
    },
];

pub const SERVICES: &[Service] = &[
    Service {
        id: 1,
        title: "Web & Landing Page Engineering",
        summary: "Fast, mobile-first static sites with zero runtime bloat or external CDNs.",
        stack: "Rust/WASM · Tailwind · HTMX",
    },
    Service {
        id: 2,
        title: "Systems & Memory-Safe Software",
        summary: "Embedded and OS engineering, CLI utilities, and security-focused tooling.",
        stack: "Rust · Linux · Systems",
    },
    Service {
        id: 3,
        title: "Interactive & Real-Time Web Apps",
        summary: "Client-side engines compiled to WebAssembly with HTML5 Canvas rendering.",
        stack: "WebAssembly · Canvas · JS",
    },
    Service {
        id: 4,
        title: "CI/CD, TDD & Engineering Docs",
        summary: "Automated formatting, linting, unit tests, and SDD/SDLC/COCOMO II reports.",
        stack: "GitHub Actions · TDD · Docs",
    },
];

/// Projects filtered by category; "All" (or empty) returns everything.
pub fn projects_by_category(category: &str) -> Vec<&'static Project> {
    PROJECTS
        .iter()
        .filter(|p| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || p.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

pub fn project_count() -> usize {
    PROJECTS.len()
}

pub const CATEGORIES: &[&str] = &["All", "Local Business", "Campus & Community", "Creator Web"];

/// Returns the project category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of projects for a category.
pub fn projects_json(category: &str) -> String {
    let rows: Vec<String> = projects_by_category(category)
        .iter()
        .map(|p| {
            format!(
                "{{\"id\":{},\"slug\":\"{}\",\"name\":\"{}\",\"category\":\"{}\",\
                 \"stack\":\"{}\",\"summary\":\"{}\",\"live_url\":\"{}\",\"repo_url\":\"{}\"}}",
                p.id,
                esc(p.slug),
                esc(p.name),
                esc(p.category),
                esc(p.stack),
                esc(p.summary),
                esc(p.live_url),
                esc(p.repo_url)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Hand-rolled JSON array of organization services.
pub fn services_json() -> String {
    let rows: Vec<String> = SERVICES
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"title\":\"{}\",\"summary\":\"{}\",\"stack\":\"{}\"}}",
                s.id,
                esc(s.title),
                esc(s.summary),
                esc(s.stack)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_all_projects() {
        assert_eq!(projects_by_category("All").len(), PROJECTS.len());
        assert_eq!(projects_by_category("").len(), PROJECTS.len());
        assert_eq!(project_count(), 35);
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(projects_by_category("local business").len(), 14);
        assert_eq!(projects_by_category("campus & community").len(), 8);
        assert_eq!(projects_by_category("CREATOR WEB").len(), 13);
        assert!(projects_by_category("unknown").is_empty());
    }

    #[test]
    fn project_ids_are_unique() {
        for p in PROJECTS {
            assert_eq!(PROJECTS.iter().filter(|q| q.id == p.id).count(), 1);
        }
    }

    #[test]
    fn projects_json_shape() {
        let j = projects_json("Creator Web");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"slug\":\"pillowdear\""));
        assert!(j.contains("\"slug\":\"jinnytty\""));
        assert!(j.contains("\"slug\":\"savoolii\""));
        assert!(j.contains("\"slug\":\"seckoohtv\""));
        assert!(j.contains("\"slug\":\"chiochompi\""));
        assert!(j.contains("\"slug\":\"lxwstxr\""));
        assert!(j.contains("\"slug\":\"squchanvt\""));
        assert!(j.contains("\"slug\":\"yuy-ix\""));
        assert!(j.contains("\"slug\":\"embr\""));
        assert!(j.contains("\"slug\":\"nahyunworld0\""));
        assert!(j.contains("\"slug\":\"shabeltonya\""));
        assert!(j.contains("\"slug\":\"matarakan\""));
        assert_eq!(projects_json("none"), "[]");
    }

    #[test]
    fn services_json_non_empty() {
        let j = services_json();
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("Web & Landing Page Engineering"));
        assert!(j.contains("Systems & Memory-Safe Software"));
    }

    #[test]
    fn org_metadata_valid() {
        assert_eq!(ORG_NAME, "cyberia-org");
        assert!(GITHUB_URL.starts_with("https://github.com/cyberia-org"));
        assert!(MAINTAINER_URL.starts_with("https://"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Creator Web"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
