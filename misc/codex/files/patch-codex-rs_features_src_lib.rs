--- codex-rs/features/src/lib.rs.orig
+++ codex-rs/features/src/lib.rs
@@ -1298,7 +1298,8 @@
         audience: Audience::General,
         key: "daemon_auto_start",
         stage: Stage::Stable,
-        default_enabled: true,
+        // Keep the pkg-managed FreeBSD daemon opt-in.
+        default_enabled: !cfg!(target_os = "freebsd"),
     },
     FeatureSpec {
         id: Feature::TuiWorkspace,
