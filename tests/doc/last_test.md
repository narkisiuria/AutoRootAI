# Last Cargo Test output

```bash
   Compiling AutoRootAI v0.1.0 (C:\Users\Uria Narkisi\Documents\AutoRootAI)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.23s                                   
     Running unittests src\lib.rs (target\debug\build\AutoRootAI/d8d802397dfccc59\out\AutoRootAI-d8d802397dfccc59.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\main.rs (target\debug\build\AutoRootAI/51bd7d4307fd99f8\out\AutoRootAI-51bd7d4307fd99f8.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\kernel_test.rs (target\debug\build\AutoRootAI/6320f6163e03afc3\out\kernel_test-6320f6163e03afc3.exe)

running 2 tests
test test_cron_no_vuln ... ok
test test_cron_writable_vuln ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s

     Running tests\sudo_test.rs (target\debug\build\AutoRootAI/242c5d17bc741211\out\sudo_test-242c5d17bc741211.exe)

running 2 tests
test test_sudo_no_vuln ... ok
test test_sudo_nopasswd_vuln ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.15s

     Running tests\suid_test.rs (target\debug\build\AutoRootAI/c1d9bef60ffeca8a\out\suid_test-c1d9bef60ffeca8a.exe)

running 2 tests
test test_no_vuln ... ok
test test_suid_pwnkit ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s

   Doc-tests AutoRootAI

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

PS C:\Users\Uria Narkisi\Documents\AutoRootAI> 
```