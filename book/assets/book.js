/* The Vela Programming Language — Interactive Book Runtime (offline-safe) */
(() => {
  const STORE = {
    theme: "vela-book-theme",
    font: "vela-book-font",
    size: "vela-book-size",
    width: "vela-book-width",
    read: "vela-book-read",
    last: "vela-book-last",
    sidebar: "vela-book-sidebar",
  };
  const THEMES = ["dawn", "sail", "parchment", "midnight"];
  const RING_C = 2 * Math.PI * 9;

  const root = document.documentElement;
  const pageSlug = document.body.dataset.page || "index.html";

  function readLS(key, fallback) {
    try {
      const v = localStorage.getItem(key);
      return v === null ? fallback : v;
    } catch {
      return fallback;
    }
  }
  function writeLS(key, val) {
    try { localStorage.setItem(key, val); } catch {}
  }
  function getReadSet() {
    try {
      const arr = JSON.parse(readLS(STORE.read, "[]"));
      return new Set(Array.isArray(arr) ? arr : []);
    } catch {
      return new Set();
    }
  }
  function saveReadSet(set) {
    writeLS(STORE.read, JSON.stringify([...set]));
  }

  /* ---------- Apply saved preferences immediately ---------- */
  const savedTheme = readLS(STORE.theme, "dawn");
  const savedFont = readLS(STORE.font, "sans");
  const savedWidth = readLS(STORE.width, "normal");
  let savedSize = parseFloat(readLS(STORE.size, "16.5"));
  if (!Number.isFinite(savedSize) || savedSize < 13 || savedSize > 22) savedSize = 16.5;

  function applyTheme(theme) {
    if (!THEMES.includes(theme)) theme = "dawn";
    root.dataset.theme = theme;
    writeLS(STORE.theme, theme);
    document.querySelectorAll("[data-set-theme]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.setTheme === theme);
    });
  }
  function applyFont(font) {
    font = font === "serif" ? "serif" : "sans";
    root.dataset.font = font;
    writeLS(STORE.font, font);
    document.querySelectorAll("[data-set-font]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.setFont === font);
    });
  }
  function applyWidth(width) {
    width = width === "wide" ? "wide" : "normal";
    root.dataset.width = width;
    writeLS(STORE.width, width);
    document.querySelectorAll("[data-set-width]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.setWidth === width);
    });
  }
  function applySize(sz) {
    savedSize = Math.max(13.5, Math.min(21, Math.round(sz * 2) / 2));
    root.style.setProperty("--prose-size", `${savedSize}px`);
    writeLS(STORE.size, String(savedSize));
    const out = document.getElementById("size-readout");
    if (out) out.textContent = `${savedSize}px`;
  }

  applyTheme(savedTheme);
  applyFont(savedFont);
  applyWidth(savedWidth);
  applySize(savedSize);

  if (pageSlug !== "index.html") writeLS(STORE.last, pageSlug);
  if (window.innerWidth > 960 && readLS(STORE.sidebar, "open") === "collapsed") {
    document.body.classList.add("sidebar-collapsed");
  }

  /* ---------- Build Sidebar from window.VELA_BOOK_TOC ---------- */
  const tocData = window.VELA_BOOK_TOC || [];
  const flatPages = [];
  tocData.forEach((part) => part.items.forEach((it) => flatPages.push({ ...it, part: part.part })));

  function renderSidebar() {
    const nav = document.getElementById("sidebar-nav");
    if (!nav || !tocData.length) return;
    const readSet = getReadSet();
    nav.innerHTML = "";

    tocData.forEach((group, gIdx) => {
      const wrap = document.createElement("div");
      wrap.className = "toc-part";
      const head = document.createElement("button");
      head.type = "button";
      head.className = "toc-part-title";
      head.innerHTML = `<span class="toc-part-name">${group.part}</span><span class="toc-part-meta"><span class="toc-part-count" data-part-idx="${gIdx}"></span><span class="chev">▾</span></span>`;
      head.addEventListener("click", () => wrap.classList.toggle("collapsed"));
      wrap.appendChild(head);

      const ul = document.createElement("ul");
      ul.className = "toc-list";
      group.items.forEach((item) => {
        const li = document.createElement("li");
        li.className = "toc-item";
        li.dataset.search = `${item.num || ""} ${item.title} ${group.part}`.toLowerCase();
        const a = document.createElement("a");
        a.href = item.href;
        if (item.href === pageSlug) a.classList.add("active");
        if (readSet.has(item.href)) a.classList.add("read");
        a.innerHTML =
          (item.num ? `<span class="toc-num">${item.num}</span>` : "") +
          `<span class="toc-label">${item.title}</span>` +
          (item.href !== "index.html" ? `<span class="toc-check" aria-hidden="true">✓</span>` : "");
        a.addEventListener("click", () => {
          document.body.classList.remove("sidebar-open");
          const bd = document.getElementById("sidebar-backdrop");
          if (bd) bd.classList.remove("open");
        });
        li.appendChild(a);
        ul.appendChild(li);
      });
      wrap.appendChild(ul);
      nav.appendChild(wrap);
    });

    const empty = document.createElement("div");
    empty.className = "sidebar-empty";
    empty.id = "sidebar-empty";
    empty.textContent = "No matching chapters.";
    empty.hidden = true;
    nav.appendChild(empty);

    const active = nav.querySelector("a.active");
    if (active) active.scrollIntoView({ block: "nearest" });
    updateProgressUI();
  }

  function updateProgressUI() {
    const readSet = getReadSet();
    const readable = flatPages.filter((p) => p.href !== "index.html");
    const count = readable.filter((p) => readSet.has(p.href)).length;
    const total = readable.length || 1;
    const pct = count / total;

    const ring = document.getElementById("progress-ring-fill");
    if (ring) {
      ring.style.strokeDasharray = String(RING_C);
      ring.style.strokeDashoffset = String(RING_C * (1 - pct));
    }
    const label = document.getElementById("progress-ring-text");
    if (label) label.textContent = `${count}/${readable.length}`;

    document.querySelectorAll(".toc-item a").forEach((a) => {
      const href = a.getAttribute("href");
      a.classList.toggle("read", readSet.has(href));
    });
    document.querySelectorAll(".toc-part-count[data-part-idx]").forEach((el) => {
      const group = tocData[Number(el.dataset.partIdx)];
      if (!group) return;
      const items = group.items.filter((it) => it.href !== "index.html");
      if (!items.length) { el.textContent = ""; el.classList.remove("done"); return; }
      const done = items.filter((it) => readSet.has(it.href)).length;
      el.textContent = done === items.length ? "✓" : `${done}/${items.length}`;
      el.classList.toggle("done", done === items.length);
    });
    document.querySelectorAll(".chapter-card[data-href]").forEach((card) => {
      card.classList.toggle("read", readSet.has(card.dataset.href));
    });

    const completeBtn = document.getElementById("mark-complete-btn");
    if (completeBtn) {
      const isDone = readSet.has(pageSlug);
      completeBtn.classList.toggle("done", isDone);
      completeBtn.innerHTML = isDone ? "✓ Completed" : "Mark chapter complete";
    }

    const contBtn = document.getElementById("continue-reading-btn");
    const last = readLS(STORE.last, "");
    if (contBtn && last && last !== "index.html") {
      const meta = readable.find((p) => p.href === last);
      if (meta) {
        contBtn.href = meta.href;
        contBtn.textContent = `Continue: ${meta.num ? meta.num + ". " : ""}${meta.title} →`;
        contBtn.hidden = false;
      }
    }
  }

  renderSidebar();

  /* ---------- Sidebar filter ---------- */
  const filterInput = document.getElementById("sidebar-filter-input");
  if (filterInput) {
    filterInput.addEventListener("input", () => {
      const q = filterInput.value.trim().toLowerCase();
      let anyPartVisible = false;
      document.querySelectorAll(".toc-part").forEach((part) => {
        let visible = 0;
        part.querySelectorAll(".toc-item").forEach((li) => {
          const match = !q || (li.dataset.search || "").includes(q);
          li.style.display = match ? "" : "none";
          if (match) visible++;
        });
        part.style.display = visible ? "" : "none";
        if (visible) anyPartVisible = true;
        if (q && visible) part.classList.remove("collapsed");
      });
      const empty = document.getElementById("sidebar-empty");
      if (empty) empty.hidden = anyPartVisible;
    });
  }

  /* ---------- Mark chapter complete ---------- */
  const completeBtn = document.getElementById("mark-complete-btn");
  if (completeBtn) {
    completeBtn.addEventListener("click", () => {
      const readSet = getReadSet();
      if (readSet.has(pageSlug)) readSet.delete(pageSlug);
      else readSet.add(pageSlug);
      saveReadSet(readSet);
      updateProgressUI();
    });
  }

  /* ---------- Sidebar toggle ---------- */
  const sidebarToggle = document.getElementById("sidebar-toggle");
  const backdrop = document.getElementById("sidebar-backdrop");
  function toggleSidebar() {
    if (window.innerWidth <= 960) {
      const open = document.body.classList.toggle("sidebar-open");
      if (backdrop) backdrop.classList.toggle("open", open);
    } else {
      const collapsed = document.body.classList.toggle("sidebar-collapsed");
      writeLS(STORE.sidebar, collapsed ? "collapsed" : "open");
    }
  }
  if (sidebarToggle) sidebarToggle.addEventListener("click", toggleSidebar);
  if (backdrop) {
    backdrop.addEventListener("click", () => {
      document.body.classList.remove("sidebar-open");
      backdrop.classList.remove("open");
    });
  }

  /* ---------- Settings popover ---------- */
  const settingsBtn = document.getElementById("settings-toggle");
  const settingsPop = document.getElementById("settings-popover");
  if (settingsBtn && settingsPop) {
    settingsBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      settingsPop.classList.toggle("open");
    });
    document.addEventListener("click", (e) => {
      if (!settingsPop.contains(e.target) && e.target !== settingsBtn) {
        settingsPop.classList.remove("open");
      }
    });
    settingsPop.querySelectorAll("[data-set-theme]").forEach((b) =>
      b.addEventListener("click", () => applyTheme(b.dataset.setTheme))
    );
    settingsPop.querySelectorAll("[data-set-font]").forEach((b) =>
      b.addEventListener("click", () => applyFont(b.dataset.setFont))
    );
    settingsPop.querySelectorAll("[data-set-width]").forEach((b) =>
      b.addEventListener("click", () => applyWidth(b.dataset.setWidth))
    );
    const dec = document.getElementById("font-dec");
    const inc = document.getElementById("font-inc");
    if (dec) dec.addEventListener("click", () => applySize(savedSize - 1));
    if (inc) inc.addEventListener("click", () => applySize(savedSize + 1));
  }

  /* ---------- Reading progress bar & Back-to-top ---------- */
  const progressBar = document.getElementById("read-progress");
  const backToTop = document.getElementById("back-to-top");
  function onScrollProgress() {
    const h = document.documentElement.scrollHeight - window.innerHeight;
    if (progressBar) {
      const pct = h > 0 ? Math.max(0, Math.min(1, window.scrollY / h)) : 0;
      progressBar.style.transform = `scaleX(${pct.toFixed(4)})`;
    }
    if (backToTop) {
      backToTop.classList.toggle("visible", window.scrollY > 460);
    }
  }
  window.addEventListener("scroll", onScrollProgress, { passive: true });
  onScrollProgress();
  if (backToTop) {
    backToTop.addEventListener("click", () => {
      window.scrollTo({ top: 0, behavior: "smooth" });
    });
  }

  /* ---------- Right "On This Page" outline + scroll-spy ---------- */
  const outlineList = document.getElementById("outline-list");
  const article = document.querySelector(".article");
  if (outlineList && article) {
    const headings = [...article.querySelectorAll("h2, h3")].filter((h) => h.id);
    headings.forEach((h) => {
      if (!h.querySelector(".heading-anchor")) {
        const a = document.createElement("a");
        a.className = "heading-anchor";
        a.href = `#${h.id}`;
        a.setAttribute("aria-label", `Copy link to ${h.textContent.trim()}`);
        a.title = "Copy link to section";
        a.textContent = "#";
        a.addEventListener("click", (e) => {
          e.preventDefault();
          const url = new URL(window.location.href);
          url.hash = h.id;
          history.replaceState(null, "", url.toString());
          if (navigator.clipboard) navigator.clipboard.writeText(url.toString()).catch(() => {});
          a.textContent = "✓";
          a.classList.add("copied");
          setTimeout(() => {
            a.textContent = "#";
            a.classList.remove("copied");
          }, 1100);
        });
        h.prepend(a);
      }
      const li = document.createElement("li");
      li.className = h.tagName === "H3" ? "lvl-3" : "lvl-2";
      const link = document.createElement("a");
      link.href = `#${h.id}`;
      link.textContent = h.textContent.replace(/^#/, "").trim();
      li.appendChild(link);
      outlineList.appendChild(li);
    });

    if (headings.length && "IntersectionObserver" in window) {
      const linksById = new Map();
      outlineList.querySelectorAll("a").forEach((a) => linksById.set(a.getAttribute("href").slice(1), a));
      let activeId = headings[0].id;
      const obs = new IntersectionObserver(
        (entries) => {
          const visible = entries
            .filter((e) => e.isIntersecting)
            .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
          if (visible.length) {
            activeId = visible[0].target.id;
            linksById.forEach((el, id) => el.classList.toggle("active", id === activeId));
          }
        },
        { rootMargin: "-72px 0px -68% 0px", threshold: [0, 1] }
      );
      headings.forEach((h) => obs.observe(h));
      linksById.forEach((el, id) => el.classList.toggle("active", id === activeId));
    }
  }

  /* ---------- Reading time estimate ---------- */
  const rtEl = document.getElementById("reading-time");
  if (rtEl && article) {
    const words = (article.innerText || "").trim().split(/\s+/).filter(Boolean).length;
    const mins = Math.max(2, Math.round(words / 220));
    rtEl.textContent = `~${mins} min read`;
  }

  /* ---------- Syntax Highlighters (Vela, Bash/Terminal, Tree, Output) ---------- */
  const VELA_KW = new Set([
    "task", "shape", "kind", "when", "else", "loop", "endless", "each", "in",
    "at", "match", "case", "otherwise", "new", "region", "and", "or", "not",
    "fi", "finally", "maybe", "is", "fail", "failure", "include", "block",
    "type", "actor", "spawn", "rush", "event", "assert", "xor", "nand", "nor",
    "break", "continue"
  ]);
  const VELA_CTX_KW = new Set([
    "alias", "pattern", "select", "after", "on", "before", "auto", "default", "native"
  ]);
  const VELA_CONST = new Set(["true", "false", "none"]);
  const VELA_MOD = new Set([
    "fixed", "flex", "bind", "hold", "shared", "safe", "own", "alters", "read", "priv"
  ]);
  const VELA_BUILTIN_FN = new Set(["show", "scan", "chan_new", "cancelled"]);
  const VELA_TYPES = new Set([
    "int", "int8", "int16", "int32", "int64",
    "uint", "uint8", "uint16", "uint32", "uint64", "unit",
    "float", "float32", "float64", "bool", "char", "text", "nothing",
    "ordered", "same", "similar", "shown", "frozen"
  ]);
  const VELA_UPPER_TYPES = new Set([
    "Chan", "Actor", "Commitment", "Poll",
    "LockError", "TimedOut", "Cancelled", "Poisoned",
    "ParseError", "InputError", "LoopResult", "Iterator", "Numeric"
  ]);
  const VELA_ESCAPES = new Set(["n", "t", "r", "\\", "\"", "'", "0", "{", "}"]);
  const VELA_TYPE_DECL_KW = new Set(["shape", "kind", "actor", "pattern", "alias"]);
  const VELA_FN_DECL_KW = new Set(["task", "event"]);

  function esc(s) {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }

  function isLineStart(src, idx) {
    let k = idx - 1;
    while (k >= 0 && (src[k] === " " || src[k] === "\t")) k--;
    return k < 0 || src[k] === "\n";
  }

  function findInterpEnd(src, openIdx) {
    let d = 1;
    let k = openIdx + 1;
    const n = src.length;
    while (k < n && d > 0) {
      const ch = src[k];
      if (ch === "\"") {
        k++;
        while (k < n && src[k] !== "\"") {
          if (src[k] === "\\" && k + 1 < n) k += 2;
          else k++;
        }
        if (k < n) k++;
        continue;
      }
      if (ch === "'") {
        k++;
        if (k < n && src[k] === "\\") k += 2;
        else k++;
        if (k < n && src[k] === "'") k++;
        continue;
      }
      if (ch === "{") d++;
      else if (ch === "}") d--;
      k++;
    }
    return k;
  }

  function highlightVela(src) {
    let out = "";
    let i = 0;
    const n = src.length;
    const isAlpha = (c) => /[A-Za-z_]/.test(c);
    const isAlnum = (c) => /[A-Za-z0-9_]/.test(c);
    let prevWord = "";
    let prevSig = "";

    while (i < n) {
      const c = src[i];

      if (c === "\n") {
        out += "\n";
        prevWord = "";
        prevSig = "\n";
        i++;
        continue;
      }

      if (c === " " || c === "\t" || c === "\r") {
        out += c;
        i++;
        continue;
      }

      // Comment
      if (c === ";") {
        let j = i;
        while (j < n && src[j] !== "\n") j++;
        out += `<span class="tok-cmt">${esc(src.slice(i, j))}</span>`;
        i = j;
        continue;
      }

      // String literal with escapes & nested interpolation
      if (c === "\"") {
        let j = i + 1;
        let seg = "\"";
        const flush = () => {
          if (seg) { out += `<span class="tok-str">${esc(seg)}</span>`; seg = ""; }
        };
        while (j < n && src[j] !== "\"") {
          if (src[j] === "\n") break;
          if (src[j] === "\\" && j + 1 < n) {
            const nxt = src[j + 1];
            if (VELA_ESCAPES.has(nxt)) {
              flush();
              out += `<span class="tok-esc">${esc("\\" + nxt)}</span>`;
            } else {
              seg += "\\" + nxt;
            }
            j += 2;
            continue;
          }
          if (src[j] === "{") {
            flush();
            const k = findInterpEnd(src, j);
            const inner = src.slice(j + 1, Math.max(j + 1, k - 1));
            const closed = k > j + 1 && src[k - 1] === "}";
            out += `<span class="tok-interp">{</span>${highlightVela(inner)}${closed ? `<span class="tok-interp">}</span>` : ""}`;
            j = k;
            continue;
          }
          seg += src[j];
          j++;
        }
        if (j < n && src[j] === "\"") { seg += "\""; j++; }
        flush();
        prevWord = "";
        prevSig = "\"";
        i = j;
        continue;
      }

      // Char literal
      if (c === "'") {
        let j = i + 1;
        if (j < n && src[j] === "\\" && j + 1 < n) {
          const escSeq = src.slice(j, j + 2);
          j += 2;
          const closed = j < n && src[j] === "'";
          if (closed) j++;
          out += `<span class="tok-str">'</span><span class="tok-esc">${esc(escSeq)}</span>${closed ? `<span class="tok-str">'</span>` : ""}`;
        } else {
          if (j < n) j++;
          if (j < n && src[j] === "'") j++;
          out += `<span class="tok-str">${esc(src.slice(i, j))}</span>`;
        }
        prevWord = "";
        prevSig = "'";
        i = j;
        continue;
      }

      // Directives (#test / #MACRO only at line start) & decorators ($name / $(name))
      if (c === "#" && i + 1 < n && isAlpha(src[i + 1]) && isLineStart(src, i)) {
        let j = i + 1;
        while (j < n && isAlnum(src[j])) j++;
        out += `<span class="tok-dir">${esc(src.slice(i, j))}</span>`;
        prevWord = "";
        prevSig = "#";
        i = j;
        continue;
      }
      if (c === "$" && i + 1 < n && isAlpha(src[i + 1])) {
        let j = i + 1;
        while (j < n && isAlnum(src[j])) j++;
        out += `<span class="tok-dir">${esc(src.slice(i, j))}</span>`;
        prevWord = "";
        prevSig = "$";
        i = j;
        continue;
      }
      if (c === "$" && src[i + 1] === "(") {
        let j = i + 2;
        while (j < n && src[j] !== ")" && src[j] !== "\n") j++;
        if (j < n && src[j] === ")") j++;
        out += `<span class="tok-dir">${esc(src.slice(i, j))}</span>`;
        prevWord = "";
        prevSig = "$";
        i = j;
        continue;
      }

      // Region annotation @r
      if (c === "@" && i + 1 < n && isAlpha(src[i + 1])) {
        let j = i + 1;
        while (j < n && isAlnum(src[j])) j++;
        out += `<span class="tok-reg">${esc(src.slice(i, j))}</span>`;
        prevWord = "";
        prevSig = "@";
        i = j;
        continue;
      }

      // Module path after `include` (e.g., std/web, shop/cart)
      if (prevWord === "include" && isAlpha(c)) {
        let j = i;
        while (j < n && /[A-Za-z0-9_./-]/.test(src[j])) j++;
        out += `<span class="tok-mod-path">${esc(src.slice(i, j))}</span>`;
        prevWord = "";
        prevSig = "path";
        i = j;
        continue;
      }

      // Numbers
      if (/[0-9]/.test(c)) {
        let j = i;
        if (c === "0" && (src[j + 1] === "x" || src[j + 1] === "b" || src[j + 1] === "o")) {
          j += 2;
          while (j < n && /[0-9a-fA-F_]/.test(src[j])) j++;
        } else {
          while (j < n && /[0-9_]/.test(src[j])) j++;
          if (src[j] === "." && /[0-9]/.test(src[j + 1] || "")) {
            j++;
            while (j < n && /[0-9_]/.test(src[j])) j++;
          }
          if ((src[j] === "e" || src[j] === "E") && /[0-9+-]/.test(src[j + 1] || "")) {
            j++;
            if (src[j] === "+" || src[j] === "-") j++;
            while (j < n && /[0-9_]/.test(src[j])) j++;
          }
        }
        out += `<span class="tok-num">${esc(src.slice(i, j))}</span>`;
        prevWord = "";
        prevSig = "num";
        i = j;
        continue;
      }

      // Identifiers, keywords, types, members
      if (isAlpha(c)) {
        let j = i;
        while (j < n && isAlnum(src[j])) j++;
        const word = src.slice(i, j);
        let next = j;
        while (next < n && (src[next] === " " || src[next] === "\t")) next++;
        const isCall = src[next] === "(";
        const afterDot = prevSig === ".";
        const afterColon = prevSig === ":";

        if (afterDot) {
          if (word === "this") {
            out += `<span class="tok-mod">${esc(word)}</span>`;
          } else if (isCall) {
            out += `<span class="tok-fn">${esc(word)}</span>`;
          } else if (/^[A-Z][A-Za-z0-9_]*$/.test(word)) {
            out += `<span class="tok-upper">${esc(word)}</span>`;
          } else {
            out += `<span class="tok-prop">${esc(word)}</span>`;
          }
        } else if (VELA_FN_DECL_KW.has(prevWord) && !VELA_KW.has(word)) {
          out += `<span class="tok-fn">${esc(word)}</span>`;
        } else if (VELA_TYPE_DECL_KW.has(prevWord) && !VELA_KW.has(word)) {
          out += `<span class="tok-upper">${esc(word)}</span>`;
        } else if (word === "region" && afterColon) {
          out += `<span class="tok-type">${esc(word)}</span>`;
        } else if (VELA_CONST.has(word)) {
          out += `<span class="tok-const">${esc(word)}</span>`;
        } else if (VELA_MOD.has(word)) {
          out += `<span class="tok-mod">${esc(word)}</span>`;
        } else if (VELA_KW.has(word) || VELA_CTX_KW.has(word)) {
          out += `<span class="tok-kw">${esc(word)}</span>`;
        } else if (VELA_BUILTIN_FN.has(word)) {
          out += `<span class="tok-builtin">${esc(word)}</span>`;
        } else if (VELA_TYPES.has(word)) {
          out += `<span class="tok-type">${esc(word)}</span>`;
        } else if (VELA_UPPER_TYPES.has(word) || /^[A-Z][A-Za-z0-9_]*$/.test(word)) {
          out += `<span class="tok-upper">${esc(word)}</span>`;
        } else if (isCall) {
          out += `<span class="tok-fn">${esc(word)}</span>`;
        } else {
          out += esc(word);
        }
        prevWord = word;
        prevSig = word;
        i = j;
        continue;
      }

      // Variable-length pipes |>+, !>+
      if ((c === "|" || c === "!") && src[i + 1] === ">") {
        let j = i + 2;
        while (j < n && src[j] === ">") j++;
        out += `<span class="tok-op">${esc(src.slice(i, j))}</span>`;
        prevWord = "";
        prevSig = "op";
        i = j;
        continue;
      }

      // Multi-char operators
      const three = src.slice(i, i + 3);
      if (["<<-", "->>", "..=", "...", "**="].includes(three)) {
        out += `<span class="tok-op">${esc(three)}</span>`;
        prevWord = "";
        prevSig = "op";
        i += 3;
        continue;
      }
      const two = src.slice(i, i + 2);
      if (["<-", "->", "=>", ":=", "::", "~=", "<>", "||", "==", "!=", "<=", ">=", "++", "--", "+=", "-=", "*=", "/=", "%=", "**", "^^", "~^", "~&", "~|", "<<", ">>", ".."].includes(two)) {
        out += `<span class="tok-op">${esc(two)}</span>`;
        prevWord = "";
        prevSig = two;
        i += 2;
        continue;
      }
      if ("~^&|!+-*/%<>?=#".includes(c)) {
        out += `<span class="tok-op">${esc(c)}</span>`;
        prevWord = "";
        prevSig = c;
        i++;
        continue;
      }

      out += esc(c);
      prevWord = "";
      prevSig = c;
      i++;
    }
    return out;
  }

  const BASH_CMDS = new Set([
    "vela", "cargo", "cc", "gcc", "clang", "zig", "git", "cd", "ls", "mkdir", "rm", "cp", "mv", "cat", "echo", "export", "python3", "node"
  ]);
  const BASH_SUBCMDS = new Set([
    "run", "test", "lsp", "install", "build", "fmt", "doc", "check", "bench", "clone", "status"
  ]);

  function highlightBash(src) {
    const lines = src.split("\n");
    return lines.map((line) => {
      if (/^\s*#/.test(line)) {
        return `<span class="tok-cmt">${esc(line)}</span>`;
      }
      let out = "";
      let i = 0;
      const n = line.length;
      let isCmdStart = true;
      let prevCmd = "";

      while (i < n) {
        const c = line[i];

        if (c === " " || c === "\t") {
          out += c;
          i++;
          continue;
        }
        if (c === "#") {
          out += `<span class="tok-cmt">${esc(line.slice(i))}</span>`;
          break;
        }
        if (c === "\"" || c === "'") {
          const q = c;
          let j = i + 1;
          while (j < n && line[j] !== q) {
            if (q === "\"" && line[j] === "\\" && j + 1 < n) j += 2;
            else j++;
          }
          if (j < n) j++;
          out += `<span class="tok-str">${esc(line.slice(i, j))}</span>`;
          isCmdStart = false;
          i = j;
          continue;
        }
        const two = line.slice(i, i + 2);
        if (two === "&&" || two === "||" || two === ">>") {
          out += `<span class="tok-op">${esc(two)}</span>`;
          if (two !== ">>") { isCmdStart = true; prevCmd = ""; }
          i += 2;
          continue;
        }
        if (two === "--" && (i + 2 >= n || line[i + 2] === " ")) {
          out += `<span class="tok-op">--</span>`;
          isCmdStart = false;
          i += 2;
          continue;
        }
        if (c === "|" || c === ">" || c === "<" || c === ";") {
          out += `<span class="tok-op">${esc(c)}</span>`;
          if (c === "|" || c === ";") { isCmdStart = true; prevCmd = ""; }
          i++;
          continue;
        }
        if (c === "$") {
          let j = i + 1;
          while (j < n && /[A-Za-z0-9_{}]/.test(line[j])) j++;
          out += `<span class="tok-reg">${esc(line.slice(i, j))}</span>`;
          isCmdStart = false;
          i = j;
          continue;
        }
        if (c === "-" && i + 1 < n && /[A-Za-z-]/.test(line[i + 1])) {
          let j = i + 1;
          while (j < n && /[A-Za-z0-9_-]/.test(line[j])) j++;
          out += `<span class="tok-mod">${esc(line.slice(i, j))}</span>`;
          isCmdStart = false;
          i = j;
          continue;
        }

        let j = i;
        while (j < n && !/[\s"'|&<>;]/.test(line[j])) j++;
        const tok = line.slice(i, j);
        if (isCmdStart) {
          out += BASH_CMDS.has(tok)
            ? `<span class="tok-kw">${esc(tok)}</span>`
            : `<span class="tok-fn">${esc(tok)}</span>`;
          prevCmd = tok;
          isCmdStart = false;
        } else if (BASH_SUBCMDS.has(tok) && (prevCmd === "vela" || prevCmd === "cargo" || prevCmd === "git")) {
          out += `<span class="tok-fn">${esc(tok)}</span>`;
        } else if (/^\d+$/.test(tok)) {
          out += `<span class="tok-num">${esc(tok)}</span>`;
        } else if (/[/.]/.test(tok)) {
          out += `<span class="tok-type">${esc(tok)}</span>`;
        } else {
          out += esc(tok);
        }
        i = j;
      }
      return out;
    }).join("\n");
  }

  function highlightTree(src) {
    return src.split("\n").map((line) => {
      let main = line;
      let cmt = "";
      const semi = line.indexOf(";");
      if (semi !== -1) {
        main = line.slice(0, semi);
        cmt = `<span class="tok-cmt">${esc(line.slice(semi))}</span>`;
      }
      main = esc(main)
        .replace(/([├└│─]+)/g, `<span class="tok-op">$1</span>`)
        .replace(/([A-Za-z0-9_.-]+\/)/g, `<span class="tok-fn">$1</span>`)
        .replace(/([A-Za-z0-9_.-]+\.vela)\b/g, `<span class="tok-type">$1</span>`);
      return main + cmt;
    }).join("\n");
  }

  function highlightOutput(src) {
    return src.split("\n").map((line) => {
      let out = "";
      let i = 0;
      const n = line.length;
      while (i < n) {
        const c = line[i];
        if (c === "\"") {
          let j = i + 1;
          while (j < n && line[j] !== "\"") {
            if (line[j] === "\\" && j + 1 < n) j += 2;
            else j++;
          }
          if (j < n) j++;
          out += `<span class="tok-str">${esc(line.slice(i, j))}</span>`;
          i = j;
          continue;
        }
        if (c === "[" && line.indexOf("]", i) > i && /^[A-Za-z0-9 #_-]+$/.test(line.slice(i + 1, line.indexOf("]", i)))) {
          const end = line.indexOf("]", i);
          const inner = line.slice(i + 1, end);
          if (/^[a-z]/.test(inner) || /^alert/.test(inner) || /^audit/.test(inner) || /^trace/.test(inner)) {
            out += `<span class="tok-dir">[${esc(inner)}]</span>`;
            i = end + 1;
            continue;
          }
        }
        const two = line.slice(i, i + 2);
        if (two === "->" || two === "=>") {
          out += `<span class="tok-op">${esc(two)}</span>`;
          i += 2;
          continue;
        }
        if (/[A-Za-z_]/.test(c)) {
          let j = i;
          while (j < n && /[A-Za-z0-9_]/.test(line[j])) j++;
          const w = line.slice(i, j);
          if (line[j] === "=") {
            out += `<span class="tok-prop">${esc(w)}</span><span class="tok-op">=</span>`;
            i = j + 1;
            continue;
          }
          if (w === "true" || w === "false" || w === "none") {
            out += `<span class="tok-const">${esc(w)}</span>`;
          } else {
            out += esc(w);
          }
          i = j;
          continue;
        }
        if (/[0-9]/.test(c) && (i === 0 || !/[A-Za-z_]/.test(line[i - 1]))) {
          let j = i;
          while (j < n && /[0-9._]/.test(line[j])) j++;
          out += `<span class="tok-num">${esc(line.slice(i, j))}</span>`;
          i = j;
          continue;
        }
        out += esc(c);
        i++;
      }
      return out;
    }).join("\n");
  }

  function wrapLines(highlighted) {
    const lines = highlighted.split("\n");
    if (lines.length < 2) return highlighted;
    return `<span class="code-lines">${lines
      .map((ln, idx) => `<span class="code-line"><span class="code-line-num" aria-hidden="true">${idx + 1}</span><span class="code-line-body">${ln || " "}</span></span>`)
      .join("")}</span>`;
  }

  document.querySelectorAll("pre code[data-lang]").forEach((el) => {
    const raw = el.textContent;
    el.dataset.raw = raw;
    const lang = (el.dataset.lang || "").toLowerCase();
    if (lang === "vela") {
      el.innerHTML = wrapLines(highlightVela(raw));
    } else if (lang === "bash" || lang === "sh" || lang === "shell" || lang === "terminal") {
      el.innerHTML = highlightBash(raw);
    } else if (lang === "text" || lang === "tree") {
      el.innerHTML = highlightTree(raw);
    }
  });

  document.querySelectorAll(".code-output pre code").forEach((el) => {
    const raw = el.textContent;
    el.dataset.raw = raw;
    el.innerHTML = highlightOutput(raw);
  });

  /* ---------- Copy buttons ---------- */
  document.querySelectorAll(".copy-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const card = btn.closest(".code-card");
      const code = card && card.querySelector("pre code");
      if (!code) return;
      const text = code.dataset.raw !== undefined ? code.dataset.raw : code.textContent;
      try {
        await navigator.clipboard.writeText(text);
      } catch {
        const ta = document.createElement("textarea");
        ta.value = text;
        ta.style.position = "fixed";
        ta.style.opacity = "0";
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        document.body.removeChild(ta);
      }
      const orig = btn.innerHTML;
      btn.classList.add("copied");
      btn.innerHTML = "✓ Copied";
      setTimeout(() => {
        btn.classList.remove("copied");
        btn.innerHTML = orig;
      }, 1400);
    });
  });

  /* ---------- Search Modal ---------- */
  const searchModal = document.getElementById("search-modal");
  const searchInput = document.getElementById("search-input");
  const searchResults = document.getElementById("search-results");
  const searchIndex = window.VELA_BOOK_SEARCH || [];
  let selectedIdx = 0;

  function openSearch() {
    if (!searchModal) return;
    searchModal.classList.add("open");
    if (searchInput) {
      searchInput.value = "";
      searchInput.focus();
      renderSearch("");
    }
  }
  function closeSearch() {
    if (!searchModal) return;
    searchModal.classList.remove("open");
  }

  function highlightMatches(text, terms) {
    let html = esc(text);
    terms.forEach((t) => {
      if (!t) return;
      const re = new RegExp(`(${t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")})`, "ig");
      html = html.replace(re, "<mark>$1</mark>");
    });
    return html;
  }

  function makeSnippet(body, terms) {
    const lower = body.toLowerCase();
    let pos = -1;
    for (const t of terms) {
      const p = lower.indexOf(t);
      if (p !== -1 && (pos === -1 || p < pos)) pos = p;
    }
    const start = Math.max(0, pos - 55);
    const slice = body.slice(start, start + 165).trim();
    return (start > 0 ? "…" : "") + slice + (start + 165 < body.length ? "…" : "");
  }

  const QUICK_TOPICS = ["regions", "channels", "match", "safe", "std/web", "std/gui", "pools", "rush"];

  function renderSearch(query) {
    if (!searchResults) return;
    const q = query.trim().toLowerCase();
    if (!q) {
      const chips = QUICK_TOPICS.map(
        (t) => `<button type="button" class="search-chip" data-quick-topic="${esc(t)}">${esc(t)}</button>`
      ).join("");
      searchResults.innerHTML =
        `<div class="search-empty">` +
        `<div>Type to search across all ${searchIndex.length} chapters &amp; appendices.</div>` +
        `<div class="search-chips">${chips}</div>` +
        `</div>`;
      searchResults.querySelectorAll("[data-quick-topic]").forEach((btn) => {
        btn.addEventListener("click", () => {
          if (searchInput) {
            searchInput.value = btn.dataset.quickTopic;
            searchInput.focus();
            renderSearch(searchInput.value);
          }
        });
      });
      return;
    }
    const terms = q.split(/\s+/).filter(Boolean);
    const scored = [];
    for (const doc of searchIndex) {
      const titleL = doc.title.toLowerCase();
      const bodyL = doc.body.toLowerCase();
      const headsL = (doc.headings || "").toLowerCase();
      let score = 0;
      let ok = true;
      for (const t of terms) {
        const inT = titleL.includes(t);
        const inH = headsL.includes(t);
        const inB = bodyL.includes(t);
        if (!inT && !inH && !inB) { ok = false; break; }
        if (inT) score += 12;
        if (inH) score += 6;
        if (inB) score += 2;
      }
      if (ok) scored.push({ doc, score });
    }
    scored.sort((a, b) => b.score - a.score);
    const top = scored.slice(0, 14);
    if (!top.length) {
      searchResults.innerHTML = `<div class="search-empty">No matches for “${esc(query)}”.</div>`;
      return;
    }
    selectedIdx = 0;
    searchResults.innerHTML = top
      .map(
        ({ doc }, idx) =>
          `<a class="search-hit${idx === 0 ? " selected" : ""}" href="${doc.href}">` +
          `<div class="search-hit-title">${highlightMatches(doc.title, terms)}<span class="search-hit-meta">${esc(doc.part)}</span></div>` +
          `<div class="search-hit-snippet">${highlightMatches(makeSnippet(doc.body, terms), terms)}</div>` +
          `</a>`
      )
      .join("");
  }

  document.querySelectorAll("[data-open-search]").forEach((b) => b.addEventListener("click", openSearch));
  if (searchModal) {
    searchModal.addEventListener("click", (e) => {
      if (e.target === searchModal) closeSearch();
    });
  }
  if (searchInput) {
    searchInput.addEventListener("input", () => renderSearch(searchInput.value));
    searchInput.addEventListener("keydown", (e) => {
      const hits = [...(searchResults ? searchResults.querySelectorAll(".search-hit") : [])];
      if (!hits.length) return;
      if (e.key === "ArrowDown") {
        e.preventDefault();
        selectedIdx = (selectedIdx + 1) % hits.length;
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        selectedIdx = (selectedIdx - 1 + hits.length) % hits.length;
      } else if (e.key === "Enter") {
        e.preventDefault();
        window.location.href = hits[selectedIdx].getAttribute("href");
        return;
      } else {
        return;
      }
      hits.forEach((h, i) => h.classList.toggle("selected", i === selectedIdx));
      hits[selectedIdx].scrollIntoView({ block: "nearest" });
    });
  }

  /* ---------- Keyboard shortcuts ---------- */
  document.addEventListener("keydown", (e) => {
    const tag = (document.activeElement && document.activeElement.tagName) || "";
    const typing = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      openSearch();
      return;
    }
    if (e.key === "Escape") {
      closeSearch();
      if (settingsPop) settingsPop.classList.remove("open");
      document.body.classList.remove("sidebar-open");
      if (backdrop) backdrop.classList.remove("open");
      return;
    }
    if (typing) return;

    if (e.key === "/") {
      e.preventDefault();
      openSearch();
    } else if (e.key === "t" || e.key === "T") {
      const idx = THEMES.indexOf(root.dataset.theme || "dawn");
      applyTheme(THEMES[(idx + 1) % THEMES.length]);
    } else if (e.key === "s" || e.key === "S") {
      toggleSidebar();
    } else if (e.key === "ArrowLeft") {
      const prev = document.querySelector(".pager-card.prev");
      if (prev) window.location.href = prev.getAttribute("href");
    } else if (e.key === "ArrowRight") {
      const next = document.querySelector(".pager-card.next");
      if (next) window.location.href = next.getAttribute("href");
    }
  });

  /* ---------- Subtle scroll-reveal entrance animations ---------- */
  const revealTargets = document.querySelectorAll(".diagram-card, .callout, .checkpoint, .stat-card, .chapter-card, .info-card");
  if (revealTargets.length && "IntersectionObserver" in window && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    const revObs = new IntersectionObserver(
      (entries, observer) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("revealed");
            observer.unobserve(entry.target);
          }
        });
      },
      { rootMargin: "0px 0px -30px 0px", threshold: 0.04 }
    );
    revealTargets.forEach((el) => {
      const rect = el.getBoundingClientRect();
      if (rect.top < window.innerHeight + 40) {
        el.classList.add("revealed");
      } else {
        el.classList.add("reveal");
        revObs.observe(el);
      }
    });
  }
})();
