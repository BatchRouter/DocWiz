"use strict";

const dialog = document.querySelector(".search-dialog");
const input = document.querySelector("#doc-search");
const results = document.querySelector(".search-results");
const summary = document.querySelector("#search-summary");
const searchURL = new URL(document.body.dataset.searchIndex, document.baseURI);
const siteRoot = new URL("../", searchURL);
let indexRequest;
let searchRevision = 0;
let returnFocus;

function localPage(url) {
  if (url.protocol === "file:" && url.pathname.endsWith("/")) {
    url.pathname += "index.html";
  }
  return url.href;
}

if (siteRoot.protocol === "file:") {
  for (const link of document.querySelectorAll("a[href]")) {
    link.href = localPage(new URL(link.href));
  }
}

function openSearch() {
  if (dialog.open) return;
  returnFocus = document.activeElement;
  dialog.showModal();
  input.focus();
  input.select();
  renderSearch();
}

function loadIndex() {
  indexRequest ??= new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = searchURL;
    script.onload = () => {
      if (Array.isArray(globalThis.docWizSearchIndex)) {
        resolve(globalThis.docWizSearchIndex);
      } else {
        reject(new Error("Missing search index"));
      }
    };
    script.onerror = reject;
    document.head.append(script);
  }).catch((error) => {
    indexRequest = undefined;
    throw error;
  });
  return indexRequest;
}

function rank(entry, terms, phrase) {
  const title = entry.title.toLowerCase();
  const product = entry.tool.toLowerCase();
  const body = entry.text.toLowerCase();
  let score = title.includes(phrase) ? 24 : 0;
  if (product === phrase) score += entry.url === product + "/" ? 36 : 8;

  for (const term of terms) {
    if (title.includes(term)) score += 12;
    else if (product.includes(term)) score += 8;
    else if (body.includes(term)) score += 2;
    else return 0;
  }
  return score;
}

function excerpt(text, terms) {
  const lower = text.toLowerCase();
  const offsets = terms.map((term) => lower.indexOf(term)).filter((offset) => offset >= 0);
  const start = offsets.length ? Math.max(0, Math.min(...offsets) - 33) : 0;
  const end = start + 140;
  return (start ? "…" : "") + text.slice(start, end).trim() + (text.length > end ? "…" : "");
}

async function renderSearch() {
  const revision = ++searchRevision;
  const phrase = input.value.toLowerCase().trim();
  const terms = [...new Set(phrase.match(/[\p{L}\p{N}]+/gu) ?? [])];
  results.replaceChildren();
  if (!terms.length) {
    summary.textContent = "Enter a command, tool or topic.";
    return;
  }
  summary.textContent = "Searching…";
  try {
    const index = await loadIndex();
    if (revision !== searchRevision) return;
    const matches = index
      .map((entry) => ({ entry, score: rank(entry, terms, phrase) }))
      .filter(({ score }) => score)
      .sort((left, right) => right.score - left.score)
      .slice(0, 10);
    summary.textContent = matches.length
      ? (matches.length === 10 ? "Top 10 matches" : matches.length + (matches.length === 1 ? " match" : " matches"))
      : "No matches. Try a tool name or shorter query.";
    for (const { entry } of matches) {
      const row = document.createElement("li");
      const link = document.createElement("a");
      const title = document.createElement("span");
      const detail = document.createElement("span");
      const snippet = excerpt(entry.text, terms);
      link.href = localPage(new URL(entry.url, siteRoot));
      title.className = "result-title";
      title.textContent = entry.tool + " · " + entry.title;
      detail.textContent = snippet;
      link.append(title, detail);
      row.append(link);
      results.append(row);
    }
  } catch {
    if (revision === searchRevision) {
      summary.textContent = "Search is unavailable. Use the Wiz tools links to browse the guides.";
    }
  }
}

for (const button of document.querySelectorAll("[data-search-open]")) {
  button.hidden = false;
  button.addEventListener("click", openSearch);
}
input.addEventListener("input", renderSearch);
dialog.querySelector(".search-close").addEventListener("click", () => dialog.close());
dialog.addEventListener("close", () => returnFocus?.focus());
results.addEventListener("click", (event) => {
  if (event.target.closest("a")) {
    // Focusing the opener would scroll back from the section the link leads to.
    returnFocus = null;
    dialog.close();
  }
});
dialog.addEventListener("keydown", (event) => {
  const links = [...results.querySelectorAll("a")];
  const current = links.indexOf(document.activeElement);
  if (event.key === "ArrowDown" && links.length) {
    event.preventDefault();
    links[Math.min(current + 1, links.length - 1)].focus();
  } else if (event.key === "ArrowUp" && links.length) {
    event.preventDefault();
    (links[current - 1] ?? input).focus();
  } else if (event.key === "Enter" && event.target === input && links.length) {
    event.preventDefault();
    links[0].click();
  }
});
document.addEventListener("keydown", (event) => {
  const editable = event.target instanceof Element && event.target.closest("input, textarea, select, [contenteditable]");
  const shortcut = event.key === "/" && !event.ctrlKey && !event.metaKey
    || event.key.toLowerCase() === "k" && (event.ctrlKey || event.metaKey);
  if (!editable && !event.altKey && shortcut && !dialog.open) {
    event.preventDefault();
    openSearch();
  }
});

for (const code of document.querySelectorAll(".doc-content pre > code")) {
  const pre = code.parentElement;
  const installCommand = pre.closest("[data-install-command]");
  const wrapper = document.createElement("div");
  const button = document.createElement("button");
  let reset;
  wrapper.className = "code-block";
  button.className = "copy-code";
  button.type = "button";
  button.textContent = "Copy";
  button.setAttribute("aria-label", "Copy code");
  if (installCommand) {
    button.dataset.wizInstallCopy = "";
    button.dataset.wizProduct = installCommand.dataset.wizProduct;
    button.dataset.wizOs = installCommand.dataset.wizOs;
    button.dataset.wizMethod = installCommand.dataset.wizMethod;
  }
  button.addEventListener("click", async () => {
    clearTimeout(reset);
    try {
      await navigator.clipboard.writeText(code.textContent.trimEnd());
      button.textContent = "Copied";
      button.setAttribute("aria-label", "Code copied");
      if (installCommand) {
        button.dispatchEvent(new Event("wiz:install-copy", { bubbles: true }));
      }
    } catch {
      const selection = window.getSelection();
      selection.selectAllChildren(code);
      button.textContent = "Selected";
      button.setAttribute("aria-label", "Code selected. Use your system copy shortcut.");
    }
    reset = setTimeout(() => {
      button.textContent = "Copy";
      button.setAttribute("aria-label", "Copy code");
    }, 1800);
  });
  pre.before(wrapper);
  wrapper.append(pre, button);
}
