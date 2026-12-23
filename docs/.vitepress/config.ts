import { defineConfig } from "vitepress";
import llmstxt from "vitepress-plugin-llms";

interface TransformPageData {
  title: string;
  description: string;
  relativePath: string;
  lastUpdated?: number;
  frontmatter: {
    head?: unknown[];
    description?: string;
    [key: string]: unknown;
  };
}

// Site configuration
export const SITE_URL = "https://muhammad-fiaz.github.io/PocketDB";
export const SITE_NAME = "PocketDB";
export const SITE_DESCRIPTION =
  "A fast, embedded, single-file NoSQL document database for Rust built entirely from scratch. ACID transactions, B+Tree/Hash/TTL indexes, rich query operators, WAL durability, and aggregation pipeline.";

// Google Analytics and Google Tag Manager IDs
export const GA_ID = "G-6BVYCRK57P";
export const GTM_ID = "GTM-P4M9T8ZR";

// Google AdSense Client ID
export const ADSENSE_CLIENT_ID = "ca-pub-2040560600290490";

// SEO Keywords
export const KEYWORDS =
  "rust, embedded database, nosql, document database, btree index, hash index, ttl index, acid transactions, wal, write-ahead log, aggregation pipeline, single-file database, embedded nosql, rust database, pocketdb, document store, key-value store, crash recovery, backup";

export default defineConfig({
  lang: "en-US",
  title: SITE_NAME,
  description: SITE_DESCRIPTION,
  base: "/PocketDB/",
  lastUpdated: true,
  cleanUrls: true,

  vite: {
    plugins: [llmstxt()],
  },

  head: [
    [
      "meta",
      { name: "viewport", content: "width=device-width, initial-scale=1.0" },
    ],
    ["meta", { name: "google-adsense-account", content: ADSENSE_CLIENT_ID }],
    // Primary Meta Tags
    ["meta", { name: "title", content: SITE_NAME }],
    ["meta", { name: "description", content: SITE_DESCRIPTION }],
    ["meta", { name: "keywords", content: KEYWORDS }],
    ["meta", { name: "author", content: "Muhammad Fiaz" }],
    ["meta", { name: "robots", content: "index, follow" }],
    ["meta", { name: "language", content: "English" }],
    ["meta", { name: "revisit-after", content: "7 days" }],
    ["meta", { name: "generator", content: "VitePress" }],

    // Open Graph / Facebook
    ["meta", { property: "og:type", content: "website" }],
    ["meta", { property: "og:url", content: SITE_URL }],
    ["meta", { property: "og:title", content: SITE_NAME }],
    ["meta", { property: "og:description", content: SITE_DESCRIPTION }],
    ["meta", { property: "og:image", content: `${SITE_URL}/logo.svg` }],
    ["meta", { property: "og:image:width", content: "1200" }],
    ["meta", { property: "og:image:height", content: "630" }],
    [
      "meta",
      {
        property: "og:image:alt",
        content: "PocketDB - Fast embedded NoSQL database for Rust",
      },
    ],
    ["meta", { property: "og:site_name", content: SITE_NAME }],
    ["meta", { property: "og:locale", content: "en_US" }],

    // Twitter Card
    ["meta", { name: "twitter:card", content: "summary" }],
    ["meta", { name: "twitter:url", content: SITE_URL }],
    ["meta", { name: "twitter:title", content: SITE_NAME }],
    ["meta", { name: "twitter:description", content: SITE_DESCRIPTION }],
    ["meta", { name: "twitter:image", content: `${SITE_URL}/logo.svg` }],
    ["meta", { name: "twitter:creator", content: "@muhammadfiaz_" }],

    // Favicons
    ["link", { rel: "icon", href: "/PocketDB/logo.svg" }],
    ["link", { rel: "apple-touch-icon", href: "/PocketDB/logo.svg" }],
    ["link", { rel: "manifest", href: "/PocketDB/site.webmanifest" }],
    ["link", { rel: "robots", href: "/PocketDB/robots.txt" }],

    // Theme color
    ["meta", { name: "theme-color", content: "#1a1a2e" }],
    ["meta", { name: "msapplication-TileColor", content: "#1a1a2e" }],

    // Google Analytics (gtag.js)
    [
      "script",
      {
        async: "",
        src: `https://www.googletagmanager.com/gtag/js?id=${GA_ID}`,
      },
    ],
    [
      "script",
      {},
      `window.dataLayer = window.dataLayer || [];
function gtag(){dataLayer.push(arguments);}
gtag('js', new Date());
gtag('config', '${GA_ID}');`,
    ],

    // Google Tag Manager
    ...(GTM_ID
      ? ([
          [
            "script",
            {},
            `(function(w,d,s,l,i){w[l]=w[l]||[];w[l].push({'gtm.start': new Date().getTime(),event:'gtm.js'});var f=d.getElementsByTagName(s)[0], j=d.createElement(s), dl=l!='dataLayer'?'&l='+l:''; j.async=true; j.src='https://www.googletagmanager.com/gtm.js?id='+i+dl; f.parentNode.insertBefore(j,f);})(window,document,'script','dataLayer','${GTM_ID}');`,
          ],
          [
            "noscript",
            {},
            `<iframe src="https://www.googletagmanager.com/ns.html?id=${GTM_ID}" height="0" width="0" style="display:none;visibility:hidden"></iframe>`,
          ],
        ] as [string, Record<string, string>, string][])
      : []),

    // Google AdSense
    [
      "script",
      {
        async: "",
        src: `https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js?client=${ADSENSE_CLIENT_ID}`,
        crossorigin: "anonymous",
      },
    ],
  ],

  ignoreDeadLinks: [/.*\.rs$/],

  transformPageData(pageData: TransformPageData) {
    const pageTitle = pageData.title || SITE_NAME;
    const pageDescription = pageData.description || SITE_DESCRIPTION;
    const canonicalUrl = `${SITE_URL}/${pageData.relativePath.replace(/((^|\/)index)?\.md$/, "$2").replace(/\.md$/, "")}`;

    pageData.frontmatter.head ??= [];
    pageData.frontmatter.head.push(
      ["link", { rel: "canonical", href: canonicalUrl }],
      [
        "meta",
        { property: "og:title", content: `${pageTitle} | ${SITE_NAME}` },
      ],
      ["meta", { property: "og:url", content: canonicalUrl }],
    );

    if (pageData.frontmatter.description) {
      pageData.frontmatter.head.push(
        [
          "meta",
          {
            property: "og:description",
            content: pageData.frontmatter.description,
          },
        ],
        [
          "meta",
          { name: "description", content: pageData.frontmatter.description },
        ],
      );
    }

    // Dynamic JSON-LD Schema
    const isHome = pageData.relativePath === "index.md";
    const lastUpdated = pageData.lastUpdated
      ? new Date(pageData.lastUpdated).toISOString()
      : new Date().toISOString();

    const graph: Record<string, unknown>[] = [];

    // 1. WebSite Schema
    if (isHome) {
      graph.push({
        "@type": "WebSite",
        name: SITE_NAME,
        url: SITE_URL,
        description: SITE_DESCRIPTION,
        author: {
          "@type": "Person",
          name: "Muhammad Fiaz",
          url: "https://github.com/muhammad-fiaz",
        },
      });
    }

    // 2. Main Entity Schema
    const authorSchema = {
      "@type": "Person",
      name: "Muhammad Fiaz",
      url: "https://muhammadfiaz.com",
      sameAs: [
        "https://github.com/muhammad-fiaz",
        "https://www.linkedin.com/in/muhammad-fiaz-",
        "https://x.com/muhammadfiaz_",
      ],
    };

    const primarySchema: Record<string, unknown> = {
      "@type": isHome ? "SoftwareApplication" : "TechArticle",
      name: isHome ? SITE_NAME : pageTitle,
      description: pageDescription,
      url: canonicalUrl,
      image: `${SITE_URL}/logo.svg`,
      author: authorSchema,
      publisher: {
        "@type": "Organization",
        name: SITE_NAME,
        url: SITE_URL,
        logo: {
          "@type": "ImageObject",
          url: `${SITE_URL}/logo.svg`,
        },
      },
    };

    if (isHome) {
      Object.assign(primarySchema, {
        applicationCategory: "DeveloperApplication",
        operatingSystem: "Cross-platform",
        programmingLanguage: "Rust",
        offers: {
          "@type": "Offer",
          price: "0",
          priceCurrency: "USD",
        },
        downloadUrl: "https://github.com/muhammad-fiaz/PocketDB",
        softwareVersion: "0.1.0",
        license: "https://opensource.org/licenses/MIT",
      });
    } else {
      const pathParts: string[] = String(pageData.relativePath).split("/");
      const section =
        pathParts.length > 1
          ? pathParts[0].charAt(0).toUpperCase() + pathParts[0].slice(1)
          : "Documentation";

      Object.assign(primarySchema, {
        headline: pageTitle,
        articleSection: section,
        mainEntityOfPage: {
          "@type": "WebPage",
          "@id": canonicalUrl,
        },
        datePublished: "2026-07-05T00:00:00Z",
        dateModified: lastUpdated,
      });
    }
    graph.push(primarySchema);

    // 3. BreadcrumbList Schema
    const breadcrumbs: Record<string, unknown>[] = [
      {
        "@type": "ListItem",
        position: 1,
        name: "Home",
        item: SITE_URL,
      },
    ];

    if (!isHome) {
      const pathParts: string[] = String(pageData.relativePath)
        .replace(/\.md$/, "")
        .split("/");
      let currentPath = SITE_URL;

      pathParts.forEach((part: string, index: number) => {
        currentPath += `/${part}`;
        const name = part
          .split("-")
          .map((s: string) => s.charAt(0).toUpperCase() + s.slice(1))
          .join(" ");

        breadcrumbs.push({
          "@type": "ListItem",
          position: index + 2,
          name: name,
          item: index === pathParts.length - 1 ? canonicalUrl : currentPath,
        });
      });
    }

    graph.push({
      "@type": "BreadcrumbList",
      itemListElement: breadcrumbs,
    });

    pageData.frontmatter.head.push([
      "script",
      { type: "application/ld+json" },
      JSON.stringify({
        "@context": "https://schema.org",
        "@graph": graph,
      }),
    ]);
  },

  themeConfig: {
    logo: "/logo.svg",
    siteTitle: SITE_NAME,

    nav: [
      { text: "Home", link: "/" },
      { text: "Getting Started", link: "/getting-started" },
      {
        text: "Guides",
        items: [
          { text: "Documents & PocketValue", link: "/guides/documents" },
          { text: "Collections", link: "/guides/collections" },
          { text: "Queries & Filters", link: "/guides/queries" },
          { text: "Update Operators", link: "/guides/updates" },
          { text: "Indexes", link: "/guides/indexes" },
          { text: "Transactions", link: "/guides/transactions" },
          { text: "Aggregation", link: "/guides/aggregation" },
          { text: "Joins", link: "/guides/joins" },
          { text: "Crash Recovery", link: "/guides/crash-recovery" },
          { text: "Backup & Export", link: "/guides/backup" },
        ],
      },
      {
        text: "API",
        items: [
          { text: "Database", link: "/api-reference/database" },
          { text: "Collection", link: "/api-reference/collection" },
          { text: "Document", link: "/api-reference/document" },
          { text: "Filter", link: "/api-reference/filter" },
          { text: "Pipeline", link: "/api-reference/pipeline" },
        ],
      },
      { text: "Examples", link: "/examples/basic" },
      {
        text: "Support",
        items: [
          {
            text: "Sponsor",
            link: "https://github.com/sponsors/muhammad-fiaz",
          },
          { text: "Donate", link: "https://pay.muhammadfiaz.com" },
        ],
      },
      {
        text: "GitHub",
        link: "https://github.com/muhammad-fiaz/PocketDB",
      },
    ],

    sidebar: {
      "/getting-started/": [
        {
          text: "Getting Started",
          items: [
            { text: "Introduction", link: "/getting-started" },
            { text: "Installation", link: "/getting-started#installation" },
            { text: "Quick Start", link: "/getting-started#quick-start" },
          ],
        },
      ],
      "/guides/": [
        {
          text: "Core Concepts",
          items: [
            { text: "Documents & PocketValue", link: "/guides/documents" },
            { text: "Collections", link: "/guides/collections" },
            { text: "Queries & Filters", link: "/guides/queries" },
            { text: "Update Operators", link: "/guides/updates" },
          ],
        },
        {
          text: "Indexes",
          items: [
            { text: "B+Tree Index", link: "/guides/indexes#btree-index" },
            { text: "Hash Index", link: "/guides/indexes#hash-index" },
            { text: "TTL Index", link: "/guides/indexes#ttl-index" },
            { text: "Custom Indexes", link: "/guides/indexes#creating-indexes" },
          ],
        },
        {
          text: "Transactions",
          items: [
            { text: "ACID Transactions", link: "/guides/transactions" },
            { text: "Snapshot Isolation", link: "/guides/transactions#snapshot-isolation" },
          ],
        },
        {
          text: "Aggregation",
          items: [
            { text: "Pipeline Stages", link: "/guides/aggregation" },
            { text: "Grouping", link: "/guides/aggregation#grouping" },
            { text: "Sorting", link: "/guides/aggregation#sorting" },
            { text: "Limit/Skip", link: "/guides/aggregation#limit--skip" },
          ],
        },
        {
          text: "Joins",
          items: [
            { text: "Lookup (Inner, Left, Right, Full Outer)", link: "/guides/joins" },
          ],
        },
        {
          text: "Advanced",
          items: [
            { text: "WAL & Crash Recovery", link: "/guides/crash-recovery" },
            { text: "Backup & Export", link: "/guides/backup" },
          ],
        },
      ],
      "/api-reference/": [
        {
          text: "API Reference",
          items: [
            { text: "Database", link: "/api-reference/database" },
            { text: "Collection", link: "/api-reference/collection" },
            { text: "Document", link: "/api-reference/document" },
            { text: "Filter", link: "/api-reference/filter" },
            { text: "Pipeline", link: "/api-reference/pipeline" },
          ],
        },
      ],
      "/examples/": [
        {
          text: "Examples",
          items: [
            { text: "Basic CRUD", link: "/examples/basic" },
            { text: "Queries", link: "/examples/queries" },
            { text: "Aggregation", link: "/examples/aggregation" },
            { text: "Transactions", link: "/examples/transactions" },
            { text: "Joins", link: "/examples/joins" },
          ],
        },
      ],
    },

    socialLinks: [
      { icon: "github", link: "https://github.com/muhammad-fiaz" },
    ],

    footer: {
      message: "Released under the MIT License. Built by Muhammad Fiaz.",
      copyright: `Copyright © 2026-${new Date().getFullYear()} Muhammad Fiaz`,
    },

    search: {
      provider: "local",
    },

    editLink: {
      pattern:
        "https://github.com/muhammad-fiaz/PocketDB/edit/main/docs/:path",
      text: "Edit this page on GitHub",
    },

    lastUpdated: {
      text: "Last updated",
      formatOptions: {
        dateStyle: "medium",
        timeStyle: "short",
      },
    },

    outline: {
      level: [2, 3],
    },
  },

  sitemap: {
    hostname: SITE_URL,
  },

  markdown: {
    lineNumbers: true,
  },
});
