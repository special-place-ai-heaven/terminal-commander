// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors

"use strict";

const SURFACES = Object.freeze([
  { id: "code", label: "Code mode (code_search, code_execute, status)" },
  { id: "full", label: "MCP full (60 granular tools)" },
  { id: "compact", label: "MCP compact (6 facades)" },
]);

/** `mcp-full` / `mcp-compact` are the CLI names; TC_SURFACE keeps the server's `full` / `compact`. */
function normalizeSurface(value) {
  const v = String(value).trim().toLowerCase();
  return v === "mcp-full" ? "full" : v === "mcp-compact" ? "compact" : v;
}

async function chooseSurface(o) {
  if (o.flag) return o.flag;
  if (!o.interactive) return undefined;
  const lines = SURFACES.map((s, i) => `  [${i + 1}] ${s.label}`);
  for (;;) {
    const input = await o.ask(`Tool surface:\n${lines.join("\n")}\nChoose 1-3 [1]: `);
    if (input === undefined) return undefined;
    const answer = normalizeSurface(input);
    if (answer === "") return SURFACES[0].id;
    const byNumber = SURFACES[Number(answer) - 1];
    const byName = SURFACES.find((s) => s.id === answer);
    if (byNumber || byName) return (byNumber || byName).id;
  }
}

module.exports = { chooseSurface, normalizeSurface, SURFACES };
