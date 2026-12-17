--- vendor/laravel/framework/src/Illuminate/Session/FileSessionHandler.php.orig
+++ vendor/laravel/framework/src/Illuminate/Session/FileSessionHandler.php
@@ -4,10 +4,12 @@
 
 use Illuminate\Filesystem\Filesystem;
 use Illuminate\Support\Carbon;
+use Illuminate\Support\Str;
 use SessionHandlerInterface;
+use SessionIdInterface;
 use Symfony\Component\Finder\Finder;
 
-class FileSessionHandler implements SessionHandlerInterface
+class FileSessionHandler implements SessionHandlerInterface, SessionIdInterface
 {
     /**
      * The filesystem instance.
@@ -42,6 +44,24 @@
         $this->path = $path;
         $this->files = $files;
         $this->minutes = $minutes;
+    }
+
+    /**
+     * Create an ID using the same format as Laravel's session store.
+     */
+    public function create_sid(): string
+    {
+        return Str::random(40);
+    }
+
+    /**
+     * Determine whether a session ID refers to an existing, unexpired session.
+     */
+    public function validateId(string $sessionId): bool
+    {
+        return preg_match('/\A[a-zA-Z0-9]{40}\z/', $sessionId) === 1 &&
+            $this->files->isFile($path = $this->path.'/'.$sessionId) &&
+            $this->files->lastModified($path) >= Carbon::now()->subMinutes($this->minutes)->getTimestamp();
     }
 
     /**
