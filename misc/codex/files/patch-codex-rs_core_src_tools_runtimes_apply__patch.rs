--- codex-rs/core/src/tools/runtimes/apply_patch.rs.orig
+++ codex-rs/core/src/tools/runtimes/apply_patch.rs
@@ -4,6 +4,7 @@
 //! selected turn environment filesystem for both local and remote turns, with
 //! sandboxing enforced by the explicit filesystem sandbox context.
 use crate::session::turn_context::TurnEnvironment;
+use crate::tools::handlers::apply_patch::apply_patch_file_system_sandbox;
 use crate::tools::sandboxing::Approvable;
 use crate::tools::sandboxing::ApprovalAction;
 use crate::tools::sandboxing::ExecApprovalRequirement;
@@ -182,19 +183,29 @@
         }
         let fs = req.turn_environment.environment().get_filesystem();
         let sandbox = Self::file_system_sandbox_context_for_attempt(req, attempt);
+        let sandbox = apply_patch_file_system_sandbox(&req.turn_environment, sandbox.as_ref());
+        // Keep local BSD symlink handling without changing remote executors
+        // or environments that restrict filesystem reads.
+        let local_bsd_full_read = cfg!(any(target_os = "freebsd", target_os = "openbsd"))
+            && !req.turn_environment.environment().is_remote()
+            && req
+                .turn_environment
+                .permission_profile_with_workspace_roots()
+                .file_system_sandbox_policy()
+                .has_full_disk_read_access();
         let mut stdout = Vec::new();
         let mut stderr = Vec::new();
         let result = codex_apply_patch::apply_patch_with_options(
             &req.action.patch,
             ApplyPatchOptions {
                 // Only reject links when an otherwise-required sandbox was bypassed.
-                follow_symlinks: !attempt.is_escalated(),
+                follow_symlinks: local_bsd_full_read || !attempt.is_escalated(),
             },
             &req.action.cwd,
             &mut stdout,
             &mut stderr,
             fs.as_ref(),
-            sandbox.as_ref(),
+            sandbox,
         )
         .await;
         let stdout = String::from_utf8_lossy(&stdout).into_owned();
