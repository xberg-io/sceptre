//! Native ONNX Runtime backend (`ort`).
//!
//! Wraps an `ort` [`Session`] behind the runtime-neutral [`ModelBackend`] seam.
//! Per the `backend-seam` decision, `ort` APIs are referenced only from this
//! module; the rest of the crate speaks in [`Tensor`]s. See `adrs/` for the
//! backend selection rationale.

use std::sync::Mutex;

use once_cell::sync::OnceCell;
use ort::environment::Environment;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;
use ort::value::Tensor as OrtTensor;

use super::{BackendOptions, ModelBackend, Tensor, buffer, ort_ep};
use crate::error::{OcrError, Result};

/// ONNX Runtime allows one environment per process and it must outlive every session,
/// so whichever of [`environment`] and [`adopt_environment`] fills this first wins.
static ENVIRONMENT: OnceCell<Environment> = OnceCell::new();

/// Preload a native ONNX Runtime before initializing the shared environment.
///
/// With Sceptre's `ort-dynamic` feature, this passes `selected_path` to the loader
/// without reading `ORT_DYLIB_PATH`. The loader resolves relative paths using its usual
/// rules, including paths relative to the executable. Call this before any ORT use to
/// select a library for the process. The first library loaded by `ort` remains in use.
///
/// Returns `true` when dynamic selection succeeds or a runtime was already selected.
/// Returns `false` without inspecting the path when Sceptre's `ort-dynamic` feature
/// is disabled. Consumers that enable the upstream `ort/load-dynamic` feature directly
/// must also enable Sceptre's `ort-dynamic` feature to use this preloader.
/// Initialize the shared environment with [`crate::ort_environment`] afterward.
///
/// # Errors
///
/// Returns an inference error with the loader failure as its source if the selected
/// library cannot be loaded.
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub fn preload_ort_runtime(selected_path: impl AsRef<std::path::Path>) -> Result<bool> {
    #[cfg(feature = "ort-dynamic")]
    {
        ort::init_from(selected_path)
            .map(|_| true)
            .map_err(|error| inference_error("load the ONNX Runtime library", error))
    }
    #[cfg(not(feature = "ort-dynamic"))]
    {
        let _ = selected_path;
        Ok(false)
    }
}

/// Return the retained ONNX Runtime environment shared by Sceptre's probes and models.
///
/// Applications using `ort` directly must create their sessions with this environment
/// instead of calling `ort::init().build()` independently. The environment remains alive
/// for the process lifetime and can be requested concurrently.
///
/// This function does not discover an environment initialized elsewhere; hand one over with
/// [`crate::adopt_ort_environment`]. See ADR 0046 for the environment lifetime required by
/// ONNX Runtime.
///
/// # Errors
///
/// Returns an inference error with its underlying cause if environment initialization
/// fails, including when an independent caller has already initialized an environment
/// that was not adopted.
pub fn environment() -> Result<&'static Environment> {
    ENVIRONMENT.get_or_try_init(|| {
        ort::init()
            .build()
            .map_err(|error| inference_error("create an ONNX Runtime environment", error))
    })
}

/// Make Sceptre use an ONNX Runtime environment the host application already built.
///
/// ONNX Runtime allows one environment per process, so a host that builds its own, for
/// example with a global thread pool, must hand it to Sceptre rather than let Sceptre
/// build a second one. Call this before the first model load, runtime probe or
/// [`crate::ort_environment`] request. Sceptre keeps a clone for the life of the process.
///
/// Sessions then follow that environment's settings. With a global thread pool they run on
/// it, and Sceptre's per-session thread budget has no effect on ONNX Runtime. Default
/// execution providers of the environment are registered after the one selected by
/// `model.accelerator`.
///
/// Returns `false`, leaving the retained environment unchanged, when Sceptre already holds
/// one, whether it created it or adopted it earlier.
pub fn adopt_environment(environment: &Environment) -> bool {
    ENVIRONMENT.set(environment.clone()).is_ok()
}

/// ONNX Runtime session wrapper.
///
/// The session is held behind a [`Mutex`] because `ort`'s `Session::run`
/// borrows the session mutably while [`ModelBackend::run`] takes `&self`; the
/// mutex serializes calls so the backend stays `Send + Sync`.
pub(crate) struct OrtBackend {
    session: Mutex<Session>,
}

impl OrtBackend {
    /// Build a session from ONNX bytes, honoring the accelerator and thread budget.
    ///
    /// When `options.threads > 0` the session's intra-op thread pool is capped to
    /// that value; `0` leaves ONNX Runtime's own default in place. The ONNX bytes
    /// are parsed in memory, so no temporary file is written.
    ///
    /// The session runs at the maximum graph optimization level, and memory-pattern
    /// planning is disabled because the CRAFT and gen2 CRNN graphs take dynamic-width
    /// inputs; both settings preserve the computed values.
    ///
    /// Execution providers are registered before the optimization level is set,
    /// because ONNX Runtime applies EP-aware layout transforms while optimizing.
    pub(crate) fn load(model_bytes: &[u8], options: BackendOptions<'_>) -> Result<Self> {
        let builder = Session::builder(environment()?)
            .map_err(|error| inference_error("create an ONNX Runtime session builder", error))?;
        let (mut builder, accelerator) = ort_ep::apply_accelerator(builder, options.accelerator)?;
        tracing::debug!(
            requested = options.accelerator.as_str(),
            registered = accelerator.as_str(),
            "resolved the ONNX Runtime accelerator"
        );
        // `All` (ORT_ENABLE_ALL) is the highest level, applying every fusion, constant ~keep
        // folding, and layout optimization regardless of the runtime's default. ~keep
        builder = builder
            .with_optimization_level(GraphOptimizationLevel::All)
            .map_err(|error| {
                inference_error(
                    "set the ONNX Runtime graph optimization level",
                    <ort::Error>::from(error),
                )
            })?;
        // Memory-pattern pre-planning assumes stable tensor shapes; with dynamic-width ~keep
        // inputs it cannot amortize and only inflates the peak arena, so disable it. ~keep
        builder = builder.with_memory_pattern(false).map_err(|error| {
            inference_error(
                "disable ONNX Runtime memory-pattern planning",
                <ort::Error>::from(error),
            )
        })?;
        if options.threads > 0 {
            builder = builder.with_intra_threads(options.threads).map_err(|error| {
                inference_error("configure ONNX Runtime intra-op threads", <ort::Error>::from(error))
            })?;
        }
        let session = builder
            .commit_from_memory(model_bytes)
            .map_err(|error| inference_error("load the ONNX model from memory", error))?;
        Ok(Self {
            session: Mutex::new(session),
        })
    }
}

impl ModelBackend for OrtBackend {
    fn name(&self) -> &str {
        "ort"
    }

    fn run(&self, input: Tensor) -> Result<Tensor> {
        let (shape, data) = input_buffer(input);
        let value = OrtTensor::from_array((shape, data))
            .map_err(|error| inference_error("build the ONNX Runtime input tensor", error))?;

        // A panic in a prior `run` poisons the mutex; recover the guard so one bad ~keep
        // call does not permanently brick every later inference on this backend. ~keep
        let mut session = self.session.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let outputs = session
            .run(ort::inputs![value])
            .map_err(|error| inference_error("run ONNX Runtime inference", error))?;

        // The EasyOCR CRAFT and gen2 CRNN graphs are single-output. ~keep
        let output = outputs
            .values()
            .next()
            .ok_or_else(|| OcrError::inference("ONNX Runtime returned no output tensor"))?;
        let (out_shape, out_data) = output
            .try_extract_tensor::<f32>()
            .map_err(|error| inference_error("extract the ONNX Runtime output tensor", error))?;
        array_from_output(out_shape, out_data)
    }
}

/// Move a tensor's backing buffer out in row-major order with the `i64` dims `ort` expects.
///
/// Thin wrapper over the shared [`buffer::input_buffer`], which owns the layout handling.
fn input_buffer(input: Tensor) -> (Vec<i64>, Vec<f32>) {
    let (shape, data) = buffer::input_buffer(input);
    (shape_to_i64(&shape), data)
}

/// Convert an ndarray shape (`&[usize]`) to the `i64` dims `ort` expects.
fn shape_to_i64(shape: &[usize]) -> Vec<i64> {
    shape.iter().map(|&dim| dim as i64).collect()
}

/// Rebuild an owned [`Tensor`] from an `ort` output shape and its data slice.
///
/// The output shape is preserved exactly; a mismatch between the declared shape
/// and the data length is surfaced as an [`OcrError::Inference`].
fn array_from_output(dims: &[i64], data: &[f32]) -> Result<Tensor> {
    if let Some(&negative) = dims.iter().find(|&&dim| dim < 0) {
        return Err(OcrError::inference(format!(
            "ONNX Runtime returned a negative output dimension {negative} in shape {dims:?}"
        )));
    }
    let shape: Vec<usize> = dims.iter().map(|&dim| dim as usize).collect();
    buffer::array_from_parts("ONNX Runtime", &shape, data.to_vec())
}

/// Build an [`OcrError::Inference`] wrapping an `ort` error with operation context.
fn inference_error(operation: &str, source: impl std::error::Error + Send + Sync + 'static) -> OcrError {
    OcrError::Inference {
        message: format!("ONNX Runtime backend failed to {operation}"),
        source: Some(Box::new(source)),
    }
}

#[cfg(test)]
mod tests {
    use ndarray::{ArrayD, IxDyn};

    use super::*;

    #[test]
    fn shape_to_i64_converts_dims() {
        assert_eq!(shape_to_i64(&[1, 3, 64, 128]), vec![1_i64, 3, 64, 128]);
    }

    #[test]
    fn shape_to_i64_handles_empty_shape() {
        assert_eq!(shape_to_i64(&[]), Vec::<i64>::new());
    }

    #[test]
    fn array_from_output_preserves_shape() {
        let data = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        let array = array_from_output(&[1, 2, 3], &data).expect("shape matches element count");
        assert_eq!(array.shape(), &[1, 2, 3]);
        assert_eq!(array.iter().copied().collect::<Vec<_>>(), data);
    }

    #[test]
    fn array_from_output_errors_on_length_mismatch() {
        let error = array_from_output(&[2, 2], &[1.0_f32, 2.0, 3.0]).expect_err("length mismatch must fail");
        assert!(matches!(error, OcrError::Inference { .. }));
    }

    #[test]
    fn input_buffer_preserves_row_major_order_for_standard_layout() {
        let expected: Vec<f32> = (0..8).map(|value| value as f32).collect();
        let input = ArrayD::from_shape_vec(IxDyn(&[1, 2, 2, 2]), expected.clone()).expect("build the tensor");
        let manual: Vec<f32> = input.iter().copied().collect();

        let (shape, data) = input_buffer(input);

        assert_eq!(shape, vec![1_i64, 2, 2, 2]);
        assert_eq!(data, manual);
        assert_eq!(data, expected);
    }

    #[test]
    fn input_buffer_matches_iter_order_for_non_standard_layout() {
        let base = ArrayD::from_shape_vec(IxDyn(&[2, 3]), (0..6).map(|value| value as f32).collect())
            .expect("build the tensor");
        let transposed = base.t().into_owned();
        assert!(
            !transposed.is_standard_layout(),
            "transpose must be non-standard layout"
        );
        let manual: Vec<f32> = transposed.iter().copied().collect();

        let (shape, data) = input_buffer(transposed);

        assert_eq!(shape, vec![3_i64, 2]);
        assert_eq!(data, manual);
    }

    #[test]
    fn input_buffer_slices_standard_layout_with_nonzero_offset() {
        use ndarray::{Axis, Slice};
        let mut base = ArrayD::from_shape_vec(IxDyn(&[3, 2]), (0..6).map(|value| value as f32).collect())
            .expect("build the tensor");
        base.slice_axis_inplace(Axis(0), Slice::from(1..));
        assert!(base.is_standard_layout(), "the sliced array must stay standard layout");
        let manual: Vec<f32> = base.iter().copied().collect();

        let (shape, data) = input_buffer(base);

        assert_eq!(shape, vec![2_i64, 2]);
        assert_eq!(
            data, manual,
            "must return the logical elements, not the full backing buffer"
        );
    }

    #[test]
    fn array_from_output_errors_on_negative_dimension() {
        let error = array_from_output(&[-1, 2], &[1.0_f32, 2.0]).expect_err("negative dimension must fail");
        assert!(matches!(error, OcrError::Inference { .. }));
    }

    /// Probe the runtime, then load multiple sessions and run dynamic-width CRAFT inputs.
    ///
    /// Point `EASYOCR_TEST_ONNX` at a `craft_mlt_25k` detector. Each session must
    /// retain a shared environment after the runtime probe and model bytes are dropped.
    #[test]
    #[ignore = "requires the ONNX Runtime native library and a model file"]
    fn load_and_run_over_real_model() {
        let model = crate::config::ModelConfig {
            backend: crate::config::Backend::Ort,
            accelerator: crate::config::Accelerator::Cpu,
            ..crate::config::ModelConfig::default()
        };
        let runtime = crate::inference::runtime_info_for(&model).expect("probe the runtime before loading models");
        assert_eq!(runtime.accelerator_registered, Some(crate::config::Accelerator::Cpu));
        let model_path = std::env::var("EASYOCR_TEST_ONNX").expect("set EASYOCR_TEST_ONNX to an ONNX model path");
        let model_bytes = std::fs::read(&model_path).expect("read the model file");
        let options = BackendOptions {
            threads: 1,
            accelerator: crate::config::Accelerator::Cpu,
            ..BackendOptions::default()
        };
        let first = OrtBackend::load(&model_bytes, options).expect("load the first ONNX model");
        let second = OrtBackend::load(&model_bytes, options).expect("load the second ONNX model");
        drop(model_bytes);

        for backend in [first, second] {
            assert_eq!(backend.name(), "ort");
            for width in [64, 96, 64] {
                let input = ArrayD::from_elem(IxDyn(&[1, 3, 64, width]), 1.0_f32);
                let output = backend.run(input).expect("run inference");
                assert_eq!(output.len(), 32 * (width / 2) * 2);
                assert!(output.iter().all(|value| value.is_finite()), "expected finite outputs");
            }
        }
    }
}
