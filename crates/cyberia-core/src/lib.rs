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
        assert_eq!(project_count(), 7);
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(projects_by_category("local business").len(), 5);
        assert_eq!(projects_by_category("CREATOR WEB").len(), 2);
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
}
