import { expect, test } from "vitest";

import { newAddress } from "../questions.ts";
import { CREATE_SPACE_NAME, createSpaceClose, createSpaceOpen, dialogOf } from "./window.tsx";

/// Scenario: create-a-space: The form is one dialog over Home from every entry
test("the form is one dialog named Create a space over Home at /home?create-space, and closing it leads back to Home", () => {
  // Opened from any entry (or the old page): the same query over Home.
  expect(createSpaceOpen(new URLSearchParams("create-space"))).toBe(true);
  expect(createSpaceOpen(new URLSearchParams(""))).toBe(false);
  // The old address leads to the same dialog.
  expect(newAddress("/create-space", new URLSearchParams(), "")).toBe("/home?create-space");
  // Closing leads back to Home, without leaving the dialog's query in the address.
  expect(createSpaceClose()).toBe("/home");

  let closed = 0;
  const open = dialogOf(new URLSearchParams("create-space"), () => {
    closed += 1;
  });
  expect(open.isOpen).toBe(true);
  expect(open.name).toBe("Create a space");
  expect(open.name).toBe(CREATE_SPACE_NAME);
  open.onOpen(false);
  expect(closed).toBe(1);
  open.onOpen(true);
  expect(closed).toBe(1);
  // Without the query the dialog is not open.
  expect(dialogOf(new URLSearchParams(""), () => undefined).isOpen).toBe(false);
  expect(dialogOf(new URLSearchParams("create-space"), () => undefined).name).toBe("Create a space");
});
