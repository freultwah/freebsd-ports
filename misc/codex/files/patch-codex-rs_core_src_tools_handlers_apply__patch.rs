--- codex-rs/core/src/tools/handlers/apply_patch.rs.orig
+++ codex-rs/core/src/tools/handlers/apply_patch.rs
@@ -49,6 +49,7 @@
 use codex_apply_patch::ApplyPatchFileChange;
 use codex_apply_patch::Hunk;
 use codex_apply_patch::StreamingPatchParser;
+use codex_file_system::FileSystemSandboxContext;
 use codex_async_utils::OrCancelExt;
 use codex_features::Feature;
 use codex_protocol::models::AdditionalPermissionProfile;
@@ -75,5 +76,22 @@
 impl ApplyPatchHandler {
     pub(crate) fn new(multi_environment: bool) -> Self {
         Self { multi_environment }
+    }
+}
+
+pub(crate) fn apply_patch_file_system_sandbox<'a>(
+    environment: &TurnEnvironment,
+    sandbox: Option<&'a FileSystemSandboxContext>,
+) -> Option<&'a FileSystemSandboxContext> {
+    if cfg!(any(target_os = "openbsd", target_os = "freebsd"))
+        && !environment.environment().is_remote()
+        && environment
+            .permission_profile_with_workspace_roots()
+            .file_system_sandbox_policy()
+            .has_full_disk_read_access()
+    {
+        None
+    } else {
+        sandbox
     }
 }
@@ -611,7 +629,8 @@
 ) -> Result<ApplyPatchRequest, FunctionCallError> {
     let fs = turn_environment.environment().get_filesystem();
     let sandbox = turn_environment.sandbox_context(/*additional_permissions*/ None);
-    match codex_apply_patch::verify_apply_patch_args(args, cwd, fs.as_ref(), Some(&sandbox)).await {
+    let verification_sandbox = apply_patch_file_system_sandbox(turn_environment, Some(&sandbox));
+    match codex_apply_patch::verify_apply_patch_args(args, cwd, fs.as_ref(), verification_sandbox).await {
         codex_apply_patch::MaybeApplyPatchVerified::Body(changes) => {
             prepare_verified_patch(changes, turn_environment.clone(), step_context)
         }
