import { defineCatalog } from "./define-op";

/**
 * Every operation, in one list. The CLI commands and the MCP tools are made
 * from it, so the two can never disagree. Each entry has its database
 * function in aiku-page's supabase/migrations (the ops schema).
 */
export const catalog = defineCatalog([]);
