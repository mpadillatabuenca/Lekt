import assert from "node:assert/strict";
import test from "node:test";
import { CommandError, extractErrorMessage } from "../src/shared/lib/errors.ts";

test("extracts message from CommandError preserving code", () => {
  const err = new CommandError("VALIDATION", "Book title cannot be empty.");
  assert.equal(err.code, "VALIDATION");
  assert.equal(extractErrorMessage(err), "Book title cannot be empty.");
});

test("extracts message from structured backend error object and plain strings", () => {
  assert.equal(
    extractErrorMessage({ code: "NOT_FOUND", message: "Book not found" }),
    "Book not found",
  );
  assert.equal(extractErrorMessage("Network timeout"), "Network timeout");
  assert.equal(extractErrorMessage(null), "An unexpected error occurred");
});
