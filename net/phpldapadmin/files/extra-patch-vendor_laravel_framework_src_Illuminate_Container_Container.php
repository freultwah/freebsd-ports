--- vendor/laravel/framework/src/Illuminate/Container/Container.php.orig
+++ vendor/laravel/framework/src/Illuminate/Container/Container.php
@@ -1109,7 +1109,7 @@
         // hand back the results of the functions, which allows functions to be
         // used as resolvers for more fine-tuned resolution of these objects.
         if ($concrete instanceof Closure) {
-            $this->buildStack[] = spl_object_hash($concrete);
+            $this->buildStack[] = (string) spl_object_id($concrete);
 
             try {
                 return $concrete($this, $this->getLastParameterOverride());
