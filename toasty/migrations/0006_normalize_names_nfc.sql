UPDATE "uploads" SET "name" = NORMALIZE("name", NFC) WHERE "name" IS NOT NULL AND "name" IS NOT NFC NORMALIZED;
-- #[toasty::breakpoint]
UPDATE "folders" SET "name" = NORMALIZE("name", NFC) WHERE "name" IS NOT NFC NORMALIZED;
