#![cfg(feature = "ort")]

use std::process::Command;
use std::sync::{Arc, Barrier};

use ort::AsPointer;
use sceptre::{Accelerator, Backend, ModelConfig, adopt_ort_environment, ort_environment, runtime_info_for};

const CHILD_TEST_ENV: &str = "SCEPTRE_ORT_ENVIRONMENT_CHILD_TEST";
const CONCURRENT_CALLERS: usize = 8;

fn isolated(test_name: &str, run: impl FnOnce()) {
    isolated_with(test_name, |_| {}, run);
}

fn isolated_with(test_name: &str, configure: impl FnOnce(&mut Command), run: impl FnOnce()) {
    if std::env::var(CHILD_TEST_ENV).as_deref() == Ok(test_name) {
        run();
        return;
    }
    let mut command = Command::new(std::env::current_exe().expect("locate the integration test binary"));
    command
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD_TEST_ENV, test_name);
    configure(&mut command);
    let output = command
        .output()
        .expect("run the environment regression in a fresh process");
    assert!(
        output.status.success(),
        "isolated test failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed"));
}

fn assert_usable_runtime() {
    let model = ModelConfig {
        backend: Backend::Ort,
        accelerator: Accelerator::Cpu,
        ..ModelConfig::default()
    };
    let runtime = runtime_info_for(&model).expect("probe the actual ONNX Runtime");
    assert_eq!(runtime.accelerator_registered, Some(Accelerator::Cpu));
    assert!(runtime.ort.is_some(), "the native ONNX Runtime must be usable");
}

#[test]
fn should_share_the_public_environment_with_runtime_probes() {
    isolated("should_share_the_public_environment_with_runtime_probes", || {
        let environment = ort_environment().expect("initialize the shared environment");
        let _builder = ort::session::Session::builder(environment).expect("create native session options");
        assert_usable_runtime();
        assert!(std::ptr::eq(
            environment,
            ort_environment().expect("reuse the environment")
        ));
    });
}

#[test]
fn should_reuse_the_environment_initialized_by_a_runtime_probe() {
    isolated("should_reuse_the_environment_initialized_by_a_runtime_probe", || {
        assert_usable_runtime();
        let environment = ort_environment().expect("reuse the runtime probe environment");
        let _builder = ort::session::Session::builder(environment).expect("create native session options");
        assert_usable_runtime();
    });
}

#[test]
fn should_initialize_one_environment_for_concurrent_callers() {
    isolated("should_initialize_one_environment_for_concurrent_callers", || {
        let barrier = Arc::new(Barrier::new(CONCURRENT_CALLERS));
        let callers: Vec<_> = (0..CONCURRENT_CALLERS)
            .map(|_| {
                let barrier = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    barrier.wait();
                    let environment = ort_environment().expect("initialize or reuse the shared environment");
                    let _builder = ort::session::Session::builder(environment).expect("create native session options");
                    environment as *const ort::environment::Environment as usize
                })
            })
            .collect();
        let addresses: Vec<_> = callers
            .into_iter()
            .map(|caller| caller.join().expect("the environment caller must finish"))
            .collect();
        assert_eq!(addresses.len(), CONCURRENT_CALLERS);
        assert!(addresses.iter().all(|address| *address == addresses[0]));
        assert_usable_runtime();
    });
}

#[test]
fn should_retain_the_environment_after_session_options_are_dropped() {
    isolated(
        "should_retain_the_environment_after_session_options_are_dropped",
        || {
            let address = ort_environment().expect("initialize the shared environment") as *const _;
            for _ in 0..3 {
                let environment = ort_environment().expect("retain the environment between sessions");
                let builder = ort::session::Session::builder(environment).expect("create native session options");
                drop(builder);
                assert_eq!(environment as *const _, address);
                assert_usable_runtime();
            }
        },
    );
}

#[test]
fn should_preserve_the_duplicate_environment_error_for_uncoordinated_builders() {
    isolated(
        "should_preserve_the_duplicate_environment_error_for_uncoordinated_builders",
        || {
            let environment = ort_environment().expect("initialize the shared environment");
            let _builder = ort::session::Session::builder(environment).expect("create native session options");
            let error = ort::init()
                .build()
                .expect_err("an independent environment must remain an error");
            assert_eq!(error.message(), "only one environment is allowed per process");
            assert_usable_runtime();
        },
    );
}

#[test]
fn should_preserve_context_when_an_external_caller_initialized_an_environment() {
    isolated(
        "should_preserve_context_when_an_external_caller_initialized_an_environment",
        || {
            let environment = ort::init()
                .build()
                .expect("initialize an uncoordinated external environment");
            let _builder = ort::session::Session::builder(&environment).expect("create external session options");
            let error = ort_environment().expect_err("an environment that was not handed over is not discovered");
            assert!(matches!(&error, sceptre::OcrError::Inference { .. }));
            assert!(error.to_string().contains("create an ONNX Runtime environment"));
            let source = std::error::Error::source(&error).expect("preserve the native error as the source");
            assert_eq!(source.to_string(), "only one environment is allowed per process");
        },
    );
}

#[test]
fn should_use_the_environment_adopted_before_first_use() {
    isolated("should_use_the_environment_adopted_before_first_use", || {
        let external = ort::init().build().expect("build the host environment");
        let native = external.ptr();
        assert!(adopt_ort_environment(&external));
        assert!(!adopt_ort_environment(&external), "a second adoption must be refused");
        drop(external);

        let environment = ort_environment().expect("return the adopted environment");
        assert_eq!(environment.ptr(), native);
        let _builder = ort::session::Session::builder(environment).expect("create native session options");
        assert_usable_runtime();
    });
}

#[test]
fn should_recover_by_adopting_the_external_environment_after_a_failed_request() {
    isolated(
        "should_recover_by_adopting_the_external_environment_after_a_failed_request",
        || {
            let external = ort::init().build().expect("build the host environment");
            let _error = ort_environment().expect_err("a second environment cannot be built");
            assert!(adopt_ort_environment(&external));

            let environment = ort_environment().expect("return the adopted environment");
            assert_eq!(environment.ptr(), external.ptr());
            assert_usable_runtime();
        },
    );
}

/// ONNX Runtime rejects the unknown CoreML option, so a session that takes over the environment's
/// providers stops there instead of at the unreadable model bytes.
#[cfg(all(feature = "ort-coreml", target_os = "macos"))]
#[test]
fn should_ignore_the_execution_providers_of_an_adopted_environment() {
    use ort::ep::ArbitrarilyConfigurableExecutionProvider;
    use sceptre::{Language, ModelArtifact, ModelProvider, OcrConfig, Reader};

    struct UnreadableModels;

    impl ModelProvider for UnreadableModels {
        fn detector(&self) -> sceptre::Result<ModelArtifact> {
            Ok(ModelArtifact::Bytes(Arc::from(&b"not a model"[..])))
        }

        fn recognizer(&self, _language: Language) -> sceptre::Result<ModelArtifact> {
            self.detector()
        }
    }

    isolated(
        "should_ignore_the_execution_providers_of_an_adopted_environment",
        || {
            let provider = ort::ep::CoreML::default()
                .with_arbitrary_config("NotAnOption", "1")
                .build()
                .error_on_failure();
            let external = ort::init()
                .with_execution_providers([provider])
                .build()
                .expect("build the host environment");
            assert!(adopt_ort_environment(&external));

            let mut config = OcrConfig::default();
            config.model.backend = Backend::Ort;
            config.model.accelerator = Accelerator::Cpu;
            let Err(error) = Reader::builder()
                .config(config)
                .model_provider(Arc::new(UnreadableModels))
                .build_warmed()
            else {
                panic!("unreadable model bytes must not load");
            };

            let source = std::error::Error::source(&error)
                .expect("preserve the native error")
                .to_string();
            assert!(
                source.contains("rotobuf"),
                "the model bytes must be the failure: {source}"
            );
        },
    );
}

#[test]
fn should_refuse_adoption_once_an_environment_is_retained() {
    isolated("should_refuse_adoption_once_an_environment_is_retained", || {
        let environment = ort_environment().expect("initialize the shared environment");
        assert!(!adopt_ort_environment(environment));
        assert!(std::ptr::eq(
            environment,
            ort_environment().expect("reuse the environment")
        ));
        assert_usable_runtime();
    });
}

#[cfg(all(
    not(feature = "ort-dynamic"),
    not(all(target_family = "wasm", target_os = "unknown"))
))]
#[test]
fn should_skip_preloading_without_the_sceptre_dynamic_feature() {
    isolated_with(
        "should_skip_preloading_without_the_sceptre_dynamic_feature",
        |command| {
            command.env("ORT_DYLIB_PATH", "sceptre-test-missing-configured-runtime.dll");
        },
        || {
            assert!(
                !sceptre::preload_ort_runtime("sceptre-test-missing-fallback-runtime.dll")
                    .expect("static runtime preloading is a no-op")
            );
            assert_usable_runtime();
        },
    );
}

#[cfg(all(feature = "ort-dynamic", not(all(target_family = "wasm", target_os = "unknown"))))]
mod dynamic {
    use std::path::Path;

    use super::{assert_usable_runtime, isolated_with, ort_environment};
    use sceptre::preload_ort_runtime;

    #[test]
    fn should_preserve_a_typed_loader_error_for_the_selected_path() {
        let selected = Path::new("sceptre-test-missing-selected-runtime.dll");
        isolated_with(
            "dynamic::should_preserve_a_typed_loader_error_for_the_selected_path",
            |command| {
                command.env("ORT_DYLIB_PATH", "sceptre-test-missing-configured-runtime.dll");
            },
            || {
                let error = preload_ort_runtime(selected).expect_err("a missing runtime must fail");
                let source = std::error::Error::source(&error)
                    .and_then(|source| source.downcast_ref::<ort::LoadDynamicError>())
                    .expect("preserve the typed loader failure");
                assert!(
                    matches!(source, ort::LoadDynamicError::Dlopen { path, .. } if path.as_path() == selected),
                    "expected a loader failure for {selected:?}, got {source}"
                );
            },
        );
    }

    #[test]
    fn should_preload_the_selected_runtime_despite_a_conflicting_environment() {
        const SELECTED_RUNTIME: &str = "SCEPTRE_TEST_SELECTED_RUNTIME";
        const MISSING_RUNTIME: &str = "sceptre-test-missing-configured-runtime.dll";

        isolated_with(
            "dynamic::should_preload_the_selected_runtime_despite_a_conflicting_environment",
            |command| {
                let runtime = std::env::var("ORT_DYLIB_PATH")
                    .ok()
                    .filter(|path| !path.is_empty())
                    .unwrap_or_else(|| {
                        format!(
                            "{}onnxruntime{}",
                            std::env::consts::DLL_PREFIX,
                            std::env::consts::DLL_SUFFIX
                        )
                    });
                command
                    .env(SELECTED_RUNTIME, runtime)
                    .env("ORT_DYLIB_PATH", MISSING_RUNTIME);
            },
            || {
                let selected = std::env::var_os(SELECTED_RUNTIME).expect("the parent selected a runtime");
                assert!(preload_ort_runtime(selected).expect("preload the available ONNX Runtime"));
                assert!(preload_ort_runtime(MISSING_RUNTIME).expect("reuse the first loaded runtime"));
                let environment = ort_environment().expect("initialize the shared environment after preloading");
                let _builder = ort::session::Session::builder(environment).expect("create native session options");
                assert_usable_runtime();
            },
        );
    }
}

/// Counts the threads of the process, which only Linux exposes without `unsafe` code.
#[cfg(target_os = "linux")]
mod session_threads {
    use std::sync::Arc;

    use ort::environment::GlobalThreadPoolOptions;
    use sceptre::{
        Accelerator, Backend, ConcurrencyConfig, Language, ModelArtifact, ModelProvider, OcrConfig, Reader,
        adopt_ort_environment, ort_environment,
    };

    use super::isolated;

    const SESSION_THREAD_BUDGET: usize = 4;
    /// The detector and the recognizer.
    const SESSIONS: usize = 2;

    fn field(number: u8, payload: &[u8]) -> Vec<u8> {
        let length = u8::try_from(payload.len()).expect("a one-byte protobuf length");
        let mut encoded = vec![(number << 3) | 2, length];
        encoded.extend_from_slice(payload);
        encoded
    }

    fn varint_field(number: u8, value: u8) -> Vec<u8> {
        vec![number << 3, value]
    }

    fn value_info(name: &str) -> Vec<u8> {
        let dimension = field(1, &varint_field(1, 1));
        let tensor = [varint_field(1, 1), field(2, &dimension)].concat();
        let value_type = field(1, &tensor);
        [field(1, name.as_bytes()), field(2, &value_type)].concat()
    }

    /// A one-node `Identity` ONNX model, so that sessions load without model assets.
    fn identity_model() -> ModelArtifact {
        let node = [field(1, b"x"), field(2, b"y"), field(4, b"Identity")].concat();
        let graph = [
            field(1, &node),
            field(2, b"g"),
            field(11, &value_info("x")),
            field(12, &value_info("y")),
        ]
        .concat();
        let model = [varint_field(1, 8), field(7, &graph), field(8, &varint_field(2, 13))].concat();
        ModelArtifact::Bytes(Arc::from(model))
    }

    struct IdentityModels;

    impl ModelProvider for IdentityModels {
        fn detector(&self) -> sceptre::Result<ModelArtifact> {
            Ok(identity_model())
        }

        fn recognizer(&self, _language: Language) -> sceptre::Result<ModelArtifact> {
            Ok(identity_model())
        }
    }

    fn process_threads() -> usize {
        std::fs::read_dir("/proc/self/task")
            .expect("list the process threads")
            .count()
    }

    /// Threads that loading the sessions of one reader adds to the process.
    fn threads_added_by_loading_sessions() -> usize {
        let mut config = OcrConfig::default();
        config.model.backend = Backend::Ort;
        config.model.accelerator = Accelerator::Cpu;
        config.concurrency = ConcurrencyConfig {
            max_threads: Some(SESSION_THREAD_BUDGET),
        };
        // Building first starts the reader's own worker threads outside the measurement. ~keep
        let reader = Reader::builder()
            .config(config)
            .model_provider(Arc::new(IdentityModels))
            .build()
            .expect("build the reader");
        let before = process_threads();
        reader.warm_up().expect("load both sessions");
        process_threads() - before
    }

    #[test]
    fn should_start_session_threads_without_a_global_thread_pool() {
        isolated(
            "session_threads::should_start_session_threads_without_a_global_thread_pool",
            || {
                let _environment = ort_environment().expect("initialize the shared environment");
                assert_eq!(
                    threads_added_by_loading_sessions(),
                    SESSIONS * (SESSION_THREAD_BUDGET - 1)
                );
            },
        );
    }

    #[test]
    fn should_run_sessions_on_the_global_thread_pool_of_an_adopted_environment() {
        isolated(
            "session_threads::should_run_sessions_on_the_global_thread_pool_of_an_adopted_environment",
            || {
                let pool = GlobalThreadPoolOptions::default()
                    .with_intra_threads(2)
                    .expect("size the global pool");
                let external = ort::init()
                    .with_global_thread_pool(pool)
                    .build()
                    .expect("build the host environment");
                assert!(adopt_ort_environment(&external));
                assert_eq!(threads_added_by_loading_sessions(), 0);
            },
        );
    }
}
