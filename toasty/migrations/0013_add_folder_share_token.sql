ALTER TABLE "folders" ADD COLUMN "share_token" TEXT;
CREATE UNIQUE INDEX "index_folders_by_share_token" ON "folders" ("share_token");
