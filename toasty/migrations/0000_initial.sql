CREATE TABLE "folders" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "parent_id" UUID,
    "name" TEXT NOT NULL,
    "share_token" TEXT,
    "created_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_folders_by_user_id" ON "folders" ("user_id");
CREATE INDEX "index_folders_by_parent_id" ON "folders" ("parent_id");
CREATE UNIQUE INDEX "index_folders_by_share_token" ON "folders" ("share_token");
CREATE TABLE "passkey_challenges" (
    "id" UUID NOT NULL,
    "token" TEXT NOT NULL,
    "user_id" UUID,
    "state" TEXT NOT NULL,
    "expires_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_passkey_challenges_by_token" ON "passkey_challenges" ("token");
CREATE INDEX "index_passkey_challenges_by_expires_at" ON "passkey_challenges" ("expires_at");
CREATE TABLE "users" (
    "id" UUID NOT NULL,
    "email" TEXT NOT NULL,
    "password" TEXT NOT NULL,
    "first_name" TEXT,
    "last_name" TEXT,
    "display_name" TEXT,
    "phone" TEXT,
    "avatar" TEXT,
    "created_at" TEXT,
    "updated_at" TEXT,
    "created_user_id" UUID,
    "updated_user_id" UUID,
    "role" TEXT NOT NULL,
    "email_verified_at" TEXT,
    "google_linked_at" TEXT,
    "disabled_at" TEXT,
    "storage_quota_bytes" BIGINT,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_users_by_email" ON "users" ("email");
CREATE TABLE "refresh_tokens" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "token" TEXT NOT NULL,
    "session_id" UUID,
    "device_info" TEXT,
    "ip_address" TEXT,
    "expires_at" TEXT NOT NULL,
    "created_at" TEXT,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_refresh_tokens_by_user_id" ON "refresh_tokens" ("user_id");
CREATE UNIQUE INDEX "index_refresh_tokens_by_token" ON "refresh_tokens" ("token");
CREATE INDEX "index_refresh_tokens_by_session_id" ON "refresh_tokens" ("session_id");
CREATE TABLE "uploads" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "kind" TEXT NOT NULL,
    "object_key" TEXT NOT NULL,
    "folder_id" UUID,
    "name" TEXT,
    "thumbnail_key" TEXT,
    "storyboard_key" TEXT,
    "share_token" TEXT,
    "content_type" TEXT NOT NULL,
    "size" BIGINT NOT NULL,
    "status" TEXT NOT NULL,
    "created_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_uploads_by_user_id" ON "uploads" ("user_id");
CREATE UNIQUE INDEX "index_uploads_by_object_key" ON "uploads" ("object_key");
CREATE INDEX "index_uploads_by_folder_id" ON "uploads" ("folder_id");
CREATE UNIQUE INDEX "index_uploads_by_share_token" ON "uploads" ("share_token");
CREATE INDEX "index_uploads_by_status" ON "uploads" ("status");
CREATE TABLE "drive_accounts" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "email" TEXT NOT NULL,
    "refresh_token" TEXT NOT NULL,
    "created_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_drive_accounts_by_user_id" ON "drive_accounts" ("user_id");
CREATE TABLE "feedbacks" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "kind" TEXT NOT NULL,
    "status" TEXT NOT NULL,
    "title" TEXT NOT NULL,
    "message" TEXT NOT NULL,
    "page_url" TEXT NOT NULL,
    "user_agent" TEXT NOT NULL,
    "admin_note" TEXT NOT NULL,
    "created_at" TEXT NOT NULL,
    "updated_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_feedbacks_by_user_id" ON "feedbacks" ("user_id");
CREATE INDEX "index_feedbacks_by_kind" ON "feedbacks" ("kind");
CREATE INDEX "index_feedbacks_by_status" ON "feedbacks" ("status");
CREATE TABLE "passkeys" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "user_handle" UUID NOT NULL,
    "credential_id" TEXT NOT NULL,
    "name" TEXT NOT NULL,
    "credential" TEXT NOT NULL,
    "created_at" TEXT NOT NULL,
    "last_used_at" TEXT,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_passkeys_by_user_id" ON "passkeys" ("user_id");
CREATE UNIQUE INDEX "index_passkeys_by_credential_id" ON "passkeys" ("credential_id");
CREATE TABLE "email_verify_codes" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "code" TEXT NOT NULL,
    "retry_count" INTEGER NOT NULL,
    "expires_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_email_verify_codes_by_user_id" ON "email_verify_codes" ("user_id");
CREATE TABLE "password_reset_tokens" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "token" TEXT NOT NULL,
    "retry_count" INTEGER NOT NULL,
    "expires_at" TEXT NOT NULL,
    "created_at" TEXT,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_password_reset_tokens_by_user_id" ON "password_reset_tokens" ("user_id");
CREATE UNIQUE INDEX "index_password_reset_tokens_by_token" ON "password_reset_tokens" ("token");
CREATE TABLE "user_sessions" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "device_info" TEXT,
    "ip_address" TEXT,
    "city" TEXT,
    "country" TEXT,
    "created_at" TEXT NOT NULL,
    "last_active_at" TEXT NOT NULL,
    "expires_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE INDEX "index_user_sessions_by_user_id" ON "user_sessions" ("user_id");
CREATE TABLE "system_configs" (
    "id" UUID NOT NULL,
    "key" TEXT NOT NULL,
    "value" TEXT NOT NULL,
    "updated_at" TEXT NOT NULL,
    PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX "index_system_configs_by_key" ON "system_configs" ("key");
