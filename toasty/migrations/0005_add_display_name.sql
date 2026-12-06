ALTER TABLE "users" ADD COLUMN "display_name" TEXT;
-- #[toasty::breakpoint]
UPDATE "users" SET "display_name" = COALESCE(NULLIF(CONCAT_WS(' ', NULLIF(TRIM("first_name"), ''), NULLIF(TRIM("last_name"), '')), ''), SPLIT_PART("email", '@', 1));
