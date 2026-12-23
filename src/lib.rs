//! The incubating public SDK for Amphi native extensions.
//!
//! Extension authors use the safe macros in this crate. The ABI representation and the small
//! amount of pointer handling stay inside the SDK; an extension does not depend on the engine,
//! catalog, planner, or `amphi-loader`.

#![allow(unsafe_code)]

use std::cell::RefCell;
use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};

pub const ABI_V1: u32 = 1;
/// Version of the JSON request protocol carried by [`LanguageHostService`].
pub const LANGUAGE_HOST_V1: u32 = 1;
/// Version of the JSON request protocol carried by [`FunctionHostService`].
pub const FUNCTION_HOST_V1: u32 = 1;
pub const NULL: u32 = 0;
pub const BOOL: u32 = 1;
pub const INT8: u32 = 2;
pub const FLOAT8: u32 = 3;
pub const TEXT: u32 = 4;
pub const BYTES: u32 = 5;
pub const EXT: u32 = 6;
pub const DOC: u32 = 7;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Buffer {
    pub ptr: *const u8,
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ExternalInvokeRequest {
    pub connection: Buffer,
    pub provider: Buffer,
    pub operation: Buffer,
    pub request: Buffer,
}

pub type ExternalInvokeFn = extern "C" fn(
    *mut c_void,
    *const ExternalInvokeRequest,
    *mut Buffer,
    *mut ErrorBuffer,
) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ExternalInvokeService {
    pub size: u32,
    pub version: u32,
    pub invoke: Option<ExternalInvokeFn>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CommandContext {
    pub package: Buffer,
    pub namespace: Buffer,
    pub database: Buffer,
    pub session_user: Buffer,
    pub current_user: Buffer,
    pub is_admin: u8,
    pub explicit_transaction: u8,
}

pub type CommandFn =
    extern "C" fn(*const CommandContext, Buffer, *mut ErrorBuffer, *mut c_void) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CommandDefinition {
    pub size: u32,
    pub namespace: *const c_char,
    pub namespace_len: u32,
    pub requires_admin: u8,
    pub call: Option<CommandFn>,
    pub state: *mut c_void,
}

unsafe impl Sync for CommandDefinition {}
unsafe impl Send for CommandDefinition {}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CommandHostRequest {
    pub context: *const CommandContext,
    pub operation: Buffer,
    pub request: Buffer,
}

pub type CommandHostCallFn =
    extern "C" fn(*const CommandHostRequest, *mut Buffer, *mut ErrorBuffer) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CommandHostService {
    pub size: u32,
    pub version: u32,
    pub call: Option<CommandHostCallFn>,
}

pub type LanguageValidateFn = extern "C" fn(Buffer, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type LanguageCompileScalarFn =
    extern "C" fn(Buffer, *mut *mut c_void, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type LanguageCallScalarFn =
    extern "C" fn(*mut c_void, Buffer, *mut Buffer, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type LanguageCompileTableFn = LanguageCompileScalarFn;
pub type LanguageCallTableFn = LanguageCallScalarFn;
pub type LanguageOpenTableFn =
    extern "C" fn(*mut c_void, Buffer, *mut *mut c_void, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type LanguageNextTableFn =
    extern "C" fn(*mut c_void, *mut Buffer, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type LanguageFreeCursorFn = extern "C" fn(*mut c_void, *mut c_void);
pub type LanguageCompileProcedureFn = LanguageCompileScalarFn;
pub type LanguageCallProcedureFn = LanguageCallScalarFn;
pub type LanguageCompileTriggerFn = LanguageCompileScalarFn;
pub type LanguageCallTriggerFn = extern "C" fn(
    *mut c_void,
    Buffer,
    Buffer,
    Buffer,
    *mut Buffer,
    *mut ErrorBuffer,
    *mut c_void,
) -> c_int;
pub type LanguageCompileInlineFn = LanguageCompileScalarFn;
pub type LanguageCallInlineFn =
    extern "C" fn(*mut c_void, *mut Buffer, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type LanguageFreeProgramFn = extern "C" fn(*mut c_void, *mut c_void);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LanguageDefinition {
    pub size: u32,
    pub name: *const c_char,
    pub name_len: u32,
    pub api_major: u16,
    pub api_minor: u16,
    pub validate: Option<LanguageValidateFn>,
    pub compile_scalar: Option<LanguageCompileScalarFn>,
    pub call_scalar: Option<LanguageCallScalarFn>,
    pub compile_table: Option<LanguageCompileTableFn>,
    pub call_table: Option<LanguageCallTableFn>,
    pub open_table: Option<LanguageOpenTableFn>,
    pub next_table: Option<LanguageNextTableFn>,
    pub free_cursor: Option<LanguageFreeCursorFn>,
    pub compile_procedure: Option<LanguageCompileProcedureFn>,
    pub call_procedure: Option<LanguageCallProcedureFn>,
    pub compile_trigger: Option<LanguageCompileTriggerFn>,
    pub call_trigger: Option<LanguageCallTriggerFn>,
    pub compile_inline: Option<LanguageCompileInlineFn>,
    pub call_inline: Option<LanguageCallInlineFn>,
    pub free_program: Option<LanguageFreeProgramFn>,
    pub state: *mut c_void,
}

unsafe impl Sync for LanguageDefinition {}
unsafe impl Send for LanguageDefinition {}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LanguageHostRequest {
    pub operation: Buffer,
    pub request: Buffer,
}

pub type LanguageHostCallFn =
    extern "C" fn(*const LanguageHostRequest, *mut Buffer, *mut ErrorBuffer) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LanguageHostService {
    pub size: u32,
    pub version: u32,
    pub call: Option<LanguageHostCallFn>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FunctionHostRequest {
    pub operation: Buffer,
    pub request: Buffer,
}

pub type FunctionHostCallFn =
    extern "C" fn(*const FunctionHostRequest, *mut Buffer, *mut ErrorBuffer) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FunctionHostService {
    pub size: u32,
    pub version: u32,
    pub call: Option<FunctionHostCallFn>,
}

pub fn function_host_json(
    service: *const FunctionHostService,
    operation: &str,
    request: &serde_json::Value,
) -> Result<serde_json::Value> {
    if service.is_null() {
        return Err(Error::new(
            "XX000",
            "Amphi function host service is unavailable",
        ));
    }
    // SAFETY: the host returns a versioned service for the duration of the extension process.
    let service = unsafe { &*service };
    let Some(call) = service.call else {
        return Err(Error::new(
            "XX000",
            "Amphi function host service has no call operation",
        ));
    };
    let request =
        serde_json::to_vec(request).map_err(|error| Error::new("XX000", error.to_string()))?;
    let mut output = Buffer {
        ptr: std::ptr::null(),
        len: 0,
    };
    let mut error = ErrorBuffer {
        sqlstate: [0; 6],
        message: [0; 512],
    };
    let status = call(
        &FunctionHostRequest {
            operation: Buffer {
                ptr: operation.as_ptr(),
                len: operation.len(),
            },
            request: Buffer {
                ptr: request.as_ptr(),
                len: request.len(),
            },
        },
        &mut output,
        &mut error,
    );
    if status != 0 {
        return Err(Error::new(
            error_text(&error.sqlstate),
            error_text(&error.message),
        ));
    }
    let bytes = if output.len == 0 {
        &[][..]
    } else if output.ptr.is_null() {
        return Err(Error::new("XX000", "function host returned a null buffer"));
    } else {
        // SAFETY: the host borrows the response until this call returns.
        unsafe { std::slice::from_raw_parts(output.ptr, output.len) }
    };
    serde_json::from_slice(bytes).map_err(|error| Error::new("XX000", error.to_string()))
}

/// Stable operation names for the v1 procedural-language host service.
///
/// Requests remain JSON so a language package can be implemented in any language supported by
/// the native ABI. These constants keep the operation vocabulary in the public SDK instead of
/// making each extension duplicate string literals.
pub mod language_host {
    pub const BIND_SQL: &str = "bind_sql";
    pub const BIND_SQL_COMMAND: &str = "bind_sql_command";
    pub const CATALOG: &str = "catalog";
    pub const EXECUTE_SCALAR: &str = "execute_scalar";
    pub const EXECUTE_SQL: &str = "execute_sql";
    pub const EXECUTE_QUERY: &str = "execute_query";
    pub const EXECUTE_COMMAND: &str = "execute_command";
    pub const FUNCTION_SAVEPOINT: &str = "function_savepoint";
    pub const FUNCTION_RELEASE_SAVEPOINT: &str = "function_release_savepoint";
    pub const FUNCTION_ROLLBACK_SAVEPOINT: &str = "function_rollback_savepoint";
    pub const TRANSACTION: &str = "transaction";
    pub const START_INLINE: &str = "start_inline";
    pub const TRANSACTION_LEVEL: &str = "transaction_level";
    pub const RESOURCE: &str = "resource";
    pub const CHECK_CANCEL: &str = "check_cancel";
    pub const NOTICE: &str = "notice";
}

pub unsafe fn command_host_call(
    service: *const CommandHostService,
    request: &CommandHostRequest,
    output: &mut Buffer,
    error: &mut ErrorBuffer,
) -> c_int {
    if service.is_null() {
        return -1;
    }
    // SAFETY: the extension obtained this service from the host for ABI v1.
    let Some(call) = (unsafe { (*service).call }) else {
        return -1;
    };
    call(request, output, error)
}

pub fn command_host_json(
    service: *const CommandHostService,
    context: *const CommandContext,
    operation: &str,
    request: &serde_json::Value,
) -> Result<serde_json::Value> {
    let operation = operation.as_bytes();
    let request = serde_json::to_vec(request)
        .map_err(|_| Error::new("XX000", "could not encode native command host request"))?;
    let mut output = Buffer {
        ptr: std::ptr::null(),
        len: 0,
    };
    let mut error = ErrorBuffer {
        sqlstate: [0; 6],
        message: [0; 512],
    };
    let status = unsafe {
        command_host_call(
            service,
            &CommandHostRequest {
                context,
                operation: Buffer {
                    ptr: operation.as_ptr(),
                    len: operation.len(),
                },
                request: Buffer {
                    ptr: request.as_ptr(),
                    len: request.len(),
                },
            },
            &mut output,
            &mut error,
        )
    };
    if status != 0 {
        return Err(Error::new(
            error_text(&error.sqlstate),
            error_text(&error.message),
        ));
    }
    let bytes = if output.len == 0 {
        Vec::new()
    } else if output.ptr.is_null() {
        return Err(Error::new(
            "XX000",
            "native command host returned a null buffer",
        ));
    } else {
        // SAFETY: the host keeps the response borrowed until this call returns.
        unsafe { std::slice::from_raw_parts(output.ptr, output.len) }.to_vec()
    };
    serde_json::from_slice(&bytes)
        .map_err(|_| Error::new("XX000", "native command host returned invalid JSON"))
}

fn error_text<const N: usize>(value: &[c_char; N]) -> String {
    let end = value.iter().position(|byte| *byte == 0).unwrap_or(N);
    value[..end]
        .iter()
        .map(|byte| *byte as u8 as char)
        .collect()
}

pub unsafe fn invoke_external(
    service: *const ExternalInvokeService,
    request: &ExternalInvokeRequest,
    output: &mut Buffer,
    error: &mut ErrorBuffer,
) -> c_int {
    if service.is_null() {
        return -1;
    }
    // SAFETY: the extension obtained this service from the host for ABI v1.
    let Some(invoke) = (unsafe { (*service).invoke }) else {
        return -1;
    };
    invoke(std::ptr::null_mut(), request, output, error)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union ValueUnion {
    pub boolean: i32,
    pub int8: i64,
    pub float8: f64,
    pub buffer: Buffer,
}

impl std::fmt::Debug for ValueUnion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ValueUnion").finish_non_exhaustive()
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Value {
    pub tag: u32,
    pub type_oid: u32,
    pub value: ValueUnion,
}

#[repr(C)]
#[derive(Debug)]
pub struct ErrorBuffer {
    pub sqlstate: [c_char; 6],
    pub message: [c_char; 512],
}

pub type FunctionFn =
    unsafe extern "C" fn(*const Value, usize, *mut Value, *mut ErrorBuffer, *mut c_void) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FunctionDefinition {
    pub size: u32,
    pub name: *const c_char,
    pub name_len: u32,
    pub arg_count: u32,
    pub arg_types: *const u32,
    pub return_type: u32,
    pub flags: u32,
    pub call: FunctionFn,
    pub state: *mut c_void,
    pub arg_type_names: *const *const c_char,
    pub return_type_name: *const c_char,
}

pub type TypeValueFn =
    unsafe extern "C" fn(*const Value, *mut Value, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type TypeInputFn =
    unsafe extern "C" fn(*const u8, usize, *mut Value, *mut ErrorBuffer, *mut c_void) -> c_int;
pub type TypeRecvFn = TypeInputFn;
pub type TypeCompareFn = unsafe extern "C" fn(
    *const Value,
    *const Value,
    *mut i32,
    *mut ErrorBuffer,
    *mut c_void,
) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TypeDefinition {
    pub size: u32,
    pub name: *const c_char,
    pub name_len: u32,
    pub width: u32,
    pub input: Option<TypeInputFn>,
    pub output: Option<TypeValueFn>,
    pub send: Option<TypeValueFn>,
    pub recv: Option<TypeRecvFn>,
    pub compare: Option<TypeCompareFn>,
    pub encode_key: Option<TypeValueFn>,
    pub state: *mut c_void,
}

// Function definitions are immutable registration metadata. Their pointers refer to static
// names/type arrays and the callback has no mutable shared state.
unsafe impl Sync for FunctionDefinition {}
unsafe impl Send for FunctionDefinition {}
unsafe impl Sync for TypeDefinition {}
unsafe impl Send for TypeDefinition {}

#[repr(C)]
#[derive(Debug)]
pub struct Loader {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Debug)]
pub struct Host {
    pub abi_version: u32,
    pub size: u32,
    pub alloc: Option<extern "C" fn(usize) -> *mut c_void>,
    pub free: Option<extern "C" fn(*mut c_void)>,
    pub set_error: Option<extern "C" fn(*mut ErrorBuffer, *const c_char, *const c_char)>,
    pub register_type: Option<extern "C" fn(*mut Loader, *const TypeDefinition) -> c_int>,
    pub register_function: Option<extern "C" fn(*mut Loader, *const FunctionDefinition) -> c_int>,
    pub register_operator: Option<extern "C" fn(*mut Loader, *const OperatorDefinition) -> c_int>,
    pub get_service: Option<extern "C" fn(*const c_char, u32) -> *const c_void>,
    pub register_hook:
        Option<extern "C" fn(*mut Loader, *const c_char, u32, HookFn, *mut c_void) -> c_int>,
    pub register_provider: Option<extern "C" fn(*mut Loader, *const ProviderDefinition) -> c_int>,
    pub register_command: Option<extern "C" fn(*mut Loader, *const CommandDefinition) -> c_int>,
    pub register_language: Option<extern "C" fn(*mut Loader, *const LanguageDefinition) -> c_int>,
}

pub type HookFn = extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> c_int;

pub const AUDIT_PAYLOAD_V1: u32 = 1;
pub const AUDIT_STATEMENT_START: u32 = 1;
pub const AUDIT_TRANSACTION_COMMIT: u32 = 2;
pub const AUDIT_TRANSACTION_ROLLBACK: u32 = 3;
pub const AUDIT_SECURITY: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AuditPayload {
    pub version: u32,
    pub kind: u32,
    pub sql: Buffer,
    pub action: Buffer,
    pub actor: Buffer,
    pub target: Buffer,
    pub outcome: Buffer,
}

pub fn audit_kind(payload: *const c_void) -> Option<u32> {
    if payload.is_null() {
        return None;
    }
    // SAFETY: the host invokes hooks with an AuditPayload pointer for ABI v1.
    Some(unsafe { (*(payload.cast::<AuditPayload>())).kind })
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct OperatorDefinition {
    pub size: u32,
    pub name: *const c_char,
    pub name_len: u32,
    pub left_type: *const c_char,
    pub right_type: *const c_char,
    pub return_type: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderOption {
    pub name: Buffer,
    pub value: Buffer,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderColumn {
    pub name: Buffer,
    pub type_oid: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderRelation {
    pub server: Buffer,
    pub name: Buffer,
    pub schema: Buffer,
    pub server_options: *const ProviderOption,
    pub server_option_count: usize,
    pub table_options: *const ProviderOption,
    pub table_option_count: usize,
    pub columns: *const ProviderColumn,
    pub column_count: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderBatch {
    pub ptr: *const u8,
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderExportRequest {
    pub target: Buffer,
    pub options: *const ProviderOption,
    pub option_count: usize,
    pub relation: u64,
    pub parent: u64,
    pub idempotency_key: Buffer,
}

pub type ProviderValidateFn =
    extern "C" fn(*const ProviderOption, usize, *mut ErrorBuffer) -> c_int;
pub type ProviderOpenFn =
    extern "C" fn(*const ProviderRelation, *mut *mut c_void, *mut ErrorBuffer) -> c_int;
pub type ProviderNextBatchFn =
    extern "C" fn(*mut c_void, usize, *mut ProviderBatch, *mut ErrorBuffer) -> c_int;
pub type ProviderCloseFn = extern "C" fn(*mut c_void);
pub type ProviderOpenExportFn =
    extern "C" fn(*const ProviderExportRequest, *mut *mut c_void, *mut ErrorBuffer) -> c_int;
pub type ProviderWriteExportFn =
    extern "C" fn(*mut c_void, *const ProviderBatch, *mut ErrorBuffer) -> c_int;
pub type ProviderProgressFn = extern "C" fn(*mut c_void, *mut u64, *mut u64, *mut u8) -> c_int;
pub type ProviderFinishExportFn = extern "C" fn(*mut c_void, *mut ErrorBuffer) -> c_int;
pub type ProviderInvokeFn =
    extern "C" fn(*const ProviderInvokeRequest, *mut Buffer, *mut ErrorBuffer) -> c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderDefinition {
    pub size: u32,
    pub name: *const c_char,
    pub name_len: u32,
    pub validate_connection: Option<ProviderValidateFn>,
    pub validate_server: Option<ProviderValidateFn>,
    pub validate_table: Option<ProviderValidateFn>,
    pub open: Option<ProviderOpenFn>,
    pub next_batch: Option<ProviderNextBatchFn>,
    pub close: Option<ProviderCloseFn>,
    pub open_export: Option<ProviderOpenExportFn>,
    pub write_export: Option<ProviderWriteExportFn>,
    pub progress: Option<ProviderProgressFn>,
    pub finish_export: Option<ProviderFinishExportFn>,
    pub invoke: Option<ProviderInvokeFn>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProviderInvokeRequest {
    pub operation: Buffer,
    pub request: Buffer,
    pub options: *const ProviderOption,
    pub option_count: usize,
}

unsafe impl Sync for ProviderDefinition {}
unsafe impl Send for ProviderDefinition {}

#[derive(Clone, Debug, PartialEq)]
pub enum ProviderValue {
    Null,
    Bool(bool),
    Int2(i16),
    Int4(i32),
    Int8(i64),
    Float8(f64),
    Text(String),
    Bytes(Vec<u8>),
    Uuid([u8; 16]),
    Numeric(String),
    Json(String),
}

pub fn provider_buffer(value: &Buffer) -> Vec<u8> {
    if value.ptr.is_null() || value.len == 0 {
        return Vec::new();
    }
    // SAFETY: provider buffers are borrowed for the callback duration by the host contract.
    unsafe { std::slice::from_raw_parts(value.ptr, value.len) }.to_vec()
}

pub fn provider_buffer_string(value: &Buffer) -> String {
    String::from_utf8_lossy(&provider_buffer(value)).into_owned()
}

pub fn provider_options(ptr: *const ProviderOption, count: usize) -> Vec<(String, String)> {
    if ptr.is_null() || count == 0 {
        return Vec::new();
    }
    // SAFETY: the host owns this array for the callback duration and supplies its count.
    let options = unsafe { std::slice::from_raw_parts(ptr, count) };
    options
        .iter()
        .map(|option| {
            (
                provider_buffer_string(&option.name),
                provider_buffer_string(&option.value),
            )
        })
        .collect()
}

pub fn provider_relation_columns(relation: &ProviderRelation) -> Vec<(String, u32)> {
    if relation.columns.is_null() || relation.column_count == 0 {
        return Vec::new();
    }
    // SAFETY: the host owns this array for the callback duration and supplies its count.
    let columns = unsafe { std::slice::from_raw_parts(relation.columns, relation.column_count) };
    columns
        .iter()
        .map(|column| (provider_buffer_string(&column.name), column.type_oid))
        .collect()
}

pub fn provider_relation(value: *const ProviderRelation) -> Option<&'static ProviderRelation> {
    if value.is_null() {
        return None;
    }
    // SAFETY: the host keeps the relation valid for the callback duration.
    Some(unsafe { &*value })
}

pub fn provider_set_handle(output: *mut *mut c_void, state: *mut c_void) -> bool {
    if output.is_null() {
        return false;
    }
    // SAFETY: the host provided a valid output pointer for the callback duration.
    unsafe {
        *output = state;
    }
    true
}

pub fn provider_write_batch(output: *mut ProviderBatch, bytes: &[u8]) -> bool {
    if output.is_null() {
        return false;
    }
    // SAFETY: the host consumes this borrowed buffer before the next callback.
    unsafe {
        *output = ProviderBatch {
            ptr: bytes.as_ptr(),
            len: bytes.len(),
        };
    }
    true
}

pub fn provider_state_new<T>(value: T) -> *mut c_void {
    Box::into_raw(Box::new(value)).cast()
}

pub fn provider_state_mut<T>(state: *mut c_void) -> Option<&'static mut T> {
    if state.is_null() {
        return None;
    }
    // SAFETY: the provider created this pointer with provider_state_new and owns the callback.
    Some(unsafe { &mut *state.cast::<T>() })
}

pub fn provider_state_drop<T>(state: *mut c_void) {
    if !state.is_null() {
        // SAFETY: the provider created this pointer with provider_state_new exactly once.
        unsafe { drop(Box::from_raw(state.cast::<T>())) };
    }
}

pub fn provider_set_error(error: *mut ErrorBuffer, sqlstate: &str, message: &str) {
    if error.is_null() {
        return;
    }
    // SAFETY: the host owns this error buffer for the callback duration.
    let error = unsafe { &mut *error };
    error.sqlstate = [0; 6];
    error.message = [0; 512];
    for (slot, byte) in error.sqlstate.iter_mut().zip(sqlstate.bytes().take(5)) {
        *slot = byte as c_char;
    }
    for (slot, byte) in error.message.iter_mut().zip(message.bytes().take(511)) {
        *slot = byte as c_char;
    }
}

pub fn encode_provider_batch(rows: &[Vec<ProviderValue>]) -> Vec<u8> {
    let mut output = Vec::new();
    output.extend((rows.len() as u32).to_be_bytes());
    for row in rows {
        output.extend((row.len() as u32).to_be_bytes());
        for value in row {
            encode_provider_value(&mut output, value);
        }
    }
    output
}

fn encode_provider_value(output: &mut Vec<u8>, value: &ProviderValue) {
    match value {
        ProviderValue::Null => output.push(0),
        ProviderValue::Bool(value) => output.extend([1, u8::from(*value)]),
        ProviderValue::Int2(value) => {
            output.push(2);
            output.extend(value.to_be_bytes());
        }
        ProviderValue::Int4(value) => {
            output.push(3);
            output.extend(value.to_be_bytes());
        }
        ProviderValue::Int8(value) => {
            output.push(4);
            output.extend(value.to_be_bytes());
        }
        ProviderValue::Float8(value) => {
            output.push(5);
            output.extend(value.to_bits().to_be_bytes());
        }
        ProviderValue::Text(value) => encode_provider_bytes(output, 6, value.as_bytes()),
        ProviderValue::Bytes(value) => encode_provider_bytes(output, 7, value),
        ProviderValue::Uuid(value) => {
            output.push(8);
            output.extend(value);
        }
        ProviderValue::Numeric(value) => encode_provider_bytes(output, 9, value.as_bytes()),
        ProviderValue::Json(value) => encode_provider_bytes(output, 10, value.as_bytes()),
    }
}

fn encode_provider_bytes(output: &mut Vec<u8>, tag: u8, value: &[u8]) {
    output.push(tag);
    output.extend((value.len() as u32).to_be_bytes());
    output.extend(value);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub sqlstate: String,
    pub message: String,
}

impl Error {
    pub fn new(sqlstate: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            sqlstate: sqlstate.into(),
            message: message.into(),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
pub type Text = String;
pub type Bytes = Vec<u8>;
pub type Int8 = i64;
pub type Float8 = f64;
pub type Bool = bool;

pub trait AbiValue: Sized {
    const TAG: u32;
    const TYPE_OID: u32;

    fn decode(value: &Value) -> Result<Self>;
    fn encode(self, output: &mut Value) -> Result<()>;
}

impl AbiValue for String {
    const TAG: u32 = TEXT;
    const TYPE_OID: u32 = 25;

    fn decode(value: &Value) -> Result<Self> {
        if value.tag != Self::TAG || value.type_oid != Self::TYPE_OID {
            return Err(Error::new("42804", "expected text argument"));
        }
        // SAFETY: the engine owns the borrowed buffer for the duration of the callback.
        let buffer = unsafe { value.value.buffer };
        if buffer.ptr.is_null() && buffer.len != 0 {
            return Err(Error::new("XX000", "text argument has a null buffer"));
        }
        let bytes = if buffer.len == 0 {
            &[]
        } else {
            // SAFETY: the ABI guarantees that a non-null buffer spans `len` bytes.
            unsafe { std::slice::from_raw_parts(buffer.ptr, buffer.len) }
        };
        String::from_utf8(bytes.to_vec()).map_err(|_| Error::new("22021", "invalid UTF-8 text"))
    }

    fn encode(self, output: &mut Value) -> Result<()> {
        RETURN_BUFFER.with(|slot| {
            let mut slot = slot.borrow_mut();
            *slot = self.into_bytes();
            let buffer = Buffer {
                ptr: slot.as_ptr(),
                len: slot.len(),
            };
            // The engine copies the returned borrowed buffer before this callback returns.
            *output = Value {
                tag: Self::TAG,
                type_oid: Self::TYPE_OID,
                value: ValueUnion { buffer },
            };
        });
        Ok(())
    }
}

/// JSON-backed Amphi `doc` value. The engine owns the borrowed JSON buffer for the callback
/// duration and copies the encoded result before returning.
pub type Doc = serde_json::Value;

impl AbiValue for serde_json::Value {
    const TAG: u32 = DOC;
    const TYPE_OID: u32 = 3802;

    fn decode(value: &Value) -> Result<Self> {
        if value.tag != Self::TAG || value.type_oid != Self::TYPE_OID {
            return Err(Error::new("42804", "expected doc argument"));
        }
        let buffer = unsafe { value.value.buffer };
        if buffer.ptr.is_null() && buffer.len != 0 {
            return Err(Error::new("XX000", "doc argument has a null buffer"));
        }
        let bytes = if buffer.len == 0 {
            &[][..]
        } else {
            unsafe { std::slice::from_raw_parts(buffer.ptr, buffer.len) }
        };
        serde_json::from_slice(bytes)
            .map_err(|_| Error::new("22023", "doc argument is not valid JSON"))
    }

    fn encode(self, output: &mut Value) -> Result<()> {
        let bytes = serde_json::to_vec(&self)
            .map_err(|_| Error::new("22023", "doc result is not valid JSON"))?;
        RETURN_BUFFER.with(|slot| {
            let mut slot = slot.borrow_mut();
            *slot = bytes;
            *output = Value {
                tag: Self::TAG,
                type_oid: Self::TYPE_OID,
                value: ValueUnion {
                    buffer: Buffer {
                        ptr: slot.as_ptr(),
                        len: slot.len(),
                    },
                },
            };
        });
        Ok(())
    }
}

thread_local! {
    static RETURN_BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

impl AbiValue for i64 {
    const TAG: u32 = INT8;
    const TYPE_OID: u32 = 20;

    fn decode(value: &Value) -> Result<Self> {
        if value.tag != Self::TAG || value.type_oid != Self::TYPE_OID {
            return Err(Error::new("42804", "expected int8 argument"));
        }
        // SAFETY: the ABI tag selects the int8 union member.
        Ok(unsafe { value.value.int8 })
    }

    fn encode(self, output: &mut Value) -> Result<()> {
        *output = Value {
            tag: Self::TAG,
            type_oid: Self::TYPE_OID,
            value: ValueUnion { int8: self },
        };
        Ok(())
    }
}

impl AbiValue for f64 {
    const TAG: u32 = FLOAT8;
    const TYPE_OID: u32 = 701;

    fn decode(value: &Value) -> Result<Self> {
        if value.tag != Self::TAG || value.type_oid != Self::TYPE_OID {
            return Err(Error::new("42804", "expected float8 argument"));
        }
        // SAFETY: the ABI tag selects the float8 union member.
        Ok(unsafe { value.value.float8 })
    }

    fn encode(self, output: &mut Value) -> Result<()> {
        *output = Value {
            tag: Self::TAG,
            type_oid: Self::TYPE_OID,
            value: ValueUnion { float8: self },
        };
        Ok(())
    }
}

impl AbiValue for bool {
    const TAG: u32 = BOOL;
    const TYPE_OID: u32 = 16;

    fn decode(value: &Value) -> Result<Self> {
        if value.tag != Self::TAG || value.type_oid != Self::TYPE_OID {
            return Err(Error::new("42804", "expected bool argument"));
        }
        // SAFETY: the ABI tag selects the boolean union member.
        Ok(unsafe { value.value.boolean != 0 })
    }

    fn encode(self, output: &mut Value) -> Result<()> {
        *output = Value {
            tag: Self::TAG,
            type_oid: Self::TYPE_OID,
            value: ValueUnion {
                boolean: i32::from(self),
            },
        };
        Ok(())
    }
}

pub fn decode_arg<T: AbiValue>(args: *const Value, nargs: usize, index: usize) -> Result<T> {
    if args.is_null() || index >= nargs {
        return Err(Error::new("22023", "wrong number of native arguments"));
    }
    // SAFETY: the host passes `nargs` contiguous values for the callback duration.
    T::decode(unsafe { &*args.add(index) })
}

pub fn encode_result<T: AbiValue>(value: T, output: *mut Value) -> Result<()> {
    if output.is_null() {
        return Err(Error::new(
            "XX000",
            "native callback returned without an output value",
        ));
    }
    // SAFETY: the host provides a valid result pointer for the callback duration.
    value.encode(unsafe { &mut *output })
}

pub fn write_error(error: *mut ErrorBuffer, value: &Error) {
    if error.is_null() {
        return;
    }
    // SAFETY: the host provides a valid error pointer for the callback duration.
    let error = unsafe { &mut *error };
    error.sqlstate = [0; 6];
    error.message = [0; 512];
    for (slot, byte) in error
        .sqlstate
        .iter_mut()
        .zip(value.sqlstate.bytes().take(5))
    {
        *slot = byte as c_char;
    }
    for (slot, byte) in error
        .message
        .iter_mut()
        .zip(value.message.bytes().take(511))
    {
        *slot = byte as c_char;
    }
}

pub fn register_functions(
    host: *const Host,
    loader: *mut Loader,
    definitions: &[FunctionDefinition],
) -> c_int {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the engine owns a valid host table for the duration of initialization.
    let host = unsafe { &*host };
    let Some(register) = host.register_function else {
        return -1;
    };
    for definition in definitions {
        if register(loader, definition) != 0 {
            return -1;
        }
    }
    0
}

pub fn register_type(
    host: *const Host,
    loader: *mut Loader,
    definition: &'static TypeDefinition,
) -> c_int {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the engine owns a valid host table for the duration of initialization.
    let host = unsafe { &*host };
    let Some(register) = host.register_type else {
        return -1;
    };
    register(loader, definition)
}

pub fn register_providers(
    host: *const Host,
    loader: *mut Loader,
    providers: &[&'static ProviderDefinition],
) -> c_int {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the engine owns a valid host table for the duration of initialization.
    let host = unsafe { &*host };
    let Some(register) = host.register_provider else {
        return -1;
    };
    for provider in providers {
        if register(loader, *provider) != 0 {
            return -1;
        }
    }
    0
}

pub fn register_command(
    host: *const Host,
    loader: *mut Loader,
    definition: &'static CommandDefinition,
) -> c_int {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the engine owns a valid host table for the duration of initialization.
    let host = unsafe { &*host };
    let Some(register) = host.register_command else {
        return -1;
    };
    register(loader, definition)
}

pub fn register_language(
    host: *const Host,
    loader: *mut Loader,
    definition: &'static LanguageDefinition,
) -> c_int {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the engine owns a valid host table for the duration of initialization.
    let host = unsafe { &*host };
    let Some(register) = host.register_language else {
        return -1;
    };
    register(loader, definition)
}

pub fn language_host_json(
    service: *const LanguageHostService,
    operation: &str,
    request: &serde_json::Value,
) -> Result<serde_json::Value> {
    if service.is_null() {
        return Err(Error::new(
            "XX000",
            "Amphi language host service is unavailable",
        ));
    }
    // SAFETY: the host returns a versioned service for the duration of the extension process.
    let service = unsafe { &*service };
    let Some(call) = service.call else {
        return Err(Error::new(
            "XX000",
            "Amphi language host service has no call operation",
        ));
    };
    let request =
        serde_json::to_vec(request).map_err(|error| Error::new("XX000", error.to_string()))?;
    let mut output = Buffer {
        ptr: std::ptr::null(),
        len: 0,
    };
    let mut error = ErrorBuffer {
        sqlstate: [0; 6],
        message: [0; 512],
    };
    let status = call(
        &LanguageHostRequest {
            operation: Buffer {
                ptr: operation.as_ptr(),
                len: operation.len(),
            },
            request: Buffer {
                ptr: request.as_ptr(),
                len: request.len(),
            },
        },
        &mut output,
        &mut error,
    );
    if status != 0 {
        return Err(Error::new(
            language_error_text(&error.sqlstate),
            language_error_text(&error.message),
        ));
    }
    let bytes = if output.len == 0 {
        &[][..]
    } else if output.ptr.is_null() {
        return Err(Error::new("XX000", "language host returned a null buffer"));
    } else {
        // SAFETY: the host borrows the response until this call returns.
        unsafe { std::slice::from_raw_parts(output.ptr, output.len) }
    };
    serde_json::from_slice(bytes).map_err(|error| Error::new("XX000", error.to_string()))
}

fn language_error_text<const N: usize>(value: &[c_char; N]) -> String {
    let length = value.iter().position(|byte| *byte == 0).unwrap_or(N);
    value[..length]
        .iter()
        .map(|byte| *byte as u8 as char)
        .collect()
}

pub fn register_commands(
    host: *const Host,
    loader: *mut Loader,
    commands: &[&'static CommandDefinition],
) -> c_int {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the engine owns a valid host table for the duration of initialization.
    let host = unsafe { &*host };
    let Some(register) = host.register_command else {
        return -1;
    };
    for command in commands {
        if register(loader, *command) != 0 {
            return -1;
        }
    }
    0
}

#[macro_export]
macro_rules! amphi_function {
    ($module:ident, $vis:vis fn $name:ident($($arg:ident : $ty:ty),* $(,)?) -> $ret:ty $body:block) => {
        $vis fn $name($($arg: $ty),*) -> $crate::Result<$ret> $body

        $vis mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!(stringify!($name), "\0").as_bytes();
            pub static ARG_TYPES: &[u32] = &[$(<$ty as $crate::AbiValue>::TYPE_OID),*];

            pub unsafe extern "C" fn callback(
                args: *const $crate::Value,
                nargs: usize,
                result: *mut $crate::Value,
                error: *mut $crate::ErrorBuffer,
                _state: *mut ::std::ffi::c_void,
            ) -> ::std::os::raw::c_int {
                let outcome = $crate::catch_function(|| {
                    let mut indexes = 0usize..;
                    $(
                        let $arg: $ty = $crate::decode_arg(args, nargs, indexes.next().unwrap())?;
                    )*
                    let value = super::$name($($arg),*)?;
                    $crate::encode_result(value, result)
                });
                match outcome {
                    Ok(()) => 0,
                    Err(value) => {
                        $crate::write_error(error, &value);
                        -1
                    }
                }
            }

            pub static DEFINITION: $crate::FunctionDefinition = $crate::FunctionDefinition {
                size: ::std::mem::size_of::<$crate::FunctionDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                arg_count: ARG_TYPES.len() as u32,
                arg_types: ARG_TYPES.as_ptr(),
                return_type: <$ret as $crate::AbiValue>::TYPE_OID,
                flags: 0,
                call: callback,
                state: ::std::ptr::null_mut(),
                arg_type_names: ::std::ptr::null(),
                return_type_name: ::std::ptr::null(),
            };
        }
    };
}

pub fn catch_function<T>(function: impl FnOnce() -> Result<T>) -> Result<T> {
    match catch_unwind(AssertUnwindSafe(function)) {
        Ok(result) => result,
        Err(_) => Err(Error::new("XX000", "panic in native extension callback")),
    }
}

#[macro_export]
macro_rules! amphi_extension {
    (functions = [$($definition:path),* $(,)?], hooks = [$($hook:ident),* $(,)?], providers = [$($provider:ident),* $(,)?] $(,)?) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_abi_version() -> u32 { $crate::ABI_V1 }

        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_extension_init(
            host: *const $crate::Host,
            loader: *mut $crate::Loader,
        ) -> ::std::os::raw::c_int {
            let status = $crate::register_functions(host, loader, &[$($definition),*]);
            if status != 0 { return status; }
            let status = $crate::register_hooks(host, loader, &[$(($hook::NAME, $hook::VERSION, $hook::CALLBACK)),*]);
            if status != 0 { return status; }
            $crate::register_providers(host, loader, &[$(&$provider::DEFINITION),*])
        }
    };
    (functions = [$($definition:path),* $(,)?], providers = [$($provider:ident),* $(,)?] $(,)?) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_abi_version() -> u32 { $crate::ABI_V1 }

        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_extension_init(
            host: *const $crate::Host,
            loader: *mut $crate::Loader,
        ) -> ::std::os::raw::c_int {
            let status = $crate::register_functions(host, loader, &[$($definition),*]);
            if status != 0 { return status; }
            $crate::register_providers(host, loader, &[$(&$provider::DEFINITION),*])
        }
    };
    (functions = [$($definition:path),* $(,)?], hooks = [$($hook:ident),* $(,)?] $(,)?) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_abi_version() -> u32 { $crate::ABI_V1 }

        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_extension_init(
            host: *const $crate::Host,
            loader: *mut $crate::Loader,
        ) -> ::std::os::raw::c_int {
            let status = $crate::register_functions(host, loader, &[$($definition),*]);
            if status != 0 { return status; }
            $crate::register_hooks(host, loader, &[$(($hook::NAME, $hook::VERSION, $hook::CALLBACK)),*])
        }
    };
    (functions = [$($definition:path),* $(,)?]) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_abi_version() -> u32 { $crate::ABI_V1 }

        #[unsafe(no_mangle)]
        pub extern "C" fn amphi_extension_init(
            host: *const $crate::Host,
            loader: *mut $crate::Loader,
        ) -> ::std::os::raw::c_int {
            $crate::register_functions(host, loader, &[$($definition),*])
        }
    };
}

#[macro_export]
macro_rules! amphi_provider {
    ($module:ident, $name:literal, $validate_connection:path, $validate_server:path, $validate_table:path, $open:path, $next_batch:path, $close:path $(,)?) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::ProviderDefinition = $crate::ProviderDefinition {
                size: ::std::mem::size_of::<$crate::ProviderDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                validate_connection: Some($validate_connection),
                validate_server: Some($validate_server),
                validate_table: Some($validate_table),
                open: Some($open),
                next_batch: Some($next_batch),
                close: Some($close),
                open_export: None,
                write_export: None,
                progress: None,
                finish_export: None,
                invoke: None,
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_hook {
    ($module:ident, $name:literal, $version:expr, $callback:path) => {
        pub mod $module {
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static VERSION: u32 = $version;
            pub static CALLBACK: $crate::HookFn = $callback;
        }
    };
}

#[macro_export]
macro_rules! amphi_command {
    ($module:ident, $name:literal, $requires_admin:expr, $callback:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::CommandDefinition = $crate::CommandDefinition {
                size: ::std::mem::size_of::<$crate::CommandDefinition>() as u32,
                namespace: NAME.as_ptr().cast(),
                namespace_len: (NAME.len() - 1) as u32,
                requires_admin: if $requires_admin { 1 } else { 0 },
                call: Some($callback),
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_language {
    ($module:ident, $name:literal, $api_major:expr, $api_minor:expr, $validate:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::LanguageDefinition = $crate::LanguageDefinition {
                size: ::std::mem::size_of::<$crate::LanguageDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                api_major: $api_major,
                api_minor: $api_minor,
                validate: Some($validate),
                compile_scalar: None,
                call_scalar: None,
                compile_table: None,
                call_table: None,
                open_table: None,
                next_table: None,
                free_cursor: None,
                compile_procedure: None,
                call_procedure: None,
                compile_trigger: None,
                call_trigger: None,
                compile_inline: None,
                call_inline: None,
                free_program: None,
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_language_scalar {
    ($module:ident, $name:literal, $api_major:expr, $api_minor:expr, $validate:path, $compile:path, $call:path, $free:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::LanguageDefinition = $crate::LanguageDefinition {
                size: ::std::mem::size_of::<$crate::LanguageDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                api_major: $api_major,
                api_minor: $api_minor,
                validate: Some($validate),
                compile_scalar: Some($compile),
                call_scalar: Some($call),
                compile_table: None,
                call_table: None,
                open_table: None,
                next_table: None,
                free_cursor: None,
                compile_procedure: None,
                call_procedure: None,
                compile_trigger: None,
                call_trigger: None,
                compile_inline: None,
                call_inline: None,
                free_program: Some($free),
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_language_table {
    ($module:ident, $name:literal, $api_major:expr, $api_minor:expr, $validate:path, $compile:path, $call:path, $free:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::LanguageDefinition = $crate::LanguageDefinition {
                size: ::std::mem::size_of::<$crate::LanguageDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                api_major: $api_major,
                api_minor: $api_minor,
                validate: Some($validate),
                compile_scalar: None,
                call_scalar: None,
                compile_table: Some($compile),
                call_table: Some($call),
                open_table: None,
                next_table: None,
                free_cursor: None,
                compile_procedure: None,
                call_procedure: None,
                compile_trigger: None,
                call_trigger: None,
                compile_inline: None,
                call_inline: None,
                free_program: Some($free),
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_language_table_cursor {
    ($module:ident, $name:literal, $api_major:expr, $api_minor:expr, $validate:path, $compile:path, $open:path, $next:path, $free_program:path, $free_cursor:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::LanguageDefinition = $crate::LanguageDefinition {
                size: ::std::mem::size_of::<$crate::LanguageDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                api_major: $api_major,
                api_minor: $api_minor,
                validate: Some($validate),
                compile_scalar: None,
                call_scalar: None,
                compile_table: Some($compile),
                call_table: None,
                open_table: Some($open),
                next_table: Some($next),
                free_cursor: Some($free_cursor),
                compile_procedure: None,
                call_procedure: None,
                compile_trigger: None,
                call_trigger: None,
                compile_inline: None,
                call_inline: None,
                free_program: Some($free_program),
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_language_procedure {
    ($module:ident, $name:literal, $api_major:expr, $api_minor:expr, $validate:path, $compile:path, $call:path, $free:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::LanguageDefinition = $crate::LanguageDefinition {
                size: ::std::mem::size_of::<$crate::LanguageDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                api_major: $api_major,
                api_minor: $api_minor,
                validate: Some($validate),
                compile_scalar: None,
                call_scalar: None,
                compile_table: None,
                call_table: None,
                open_table: None,
                next_table: None,
                free_cursor: None,
                compile_procedure: Some($compile),
                call_procedure: Some($call),
                compile_trigger: None,
                call_trigger: None,
                compile_inline: None,
                call_inline: None,
                free_program: Some($free),
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_language_trigger {
    ($module:ident, $name:literal, $api_major:expr, $api_minor:expr, $validate:path, $compile:path, $call:path, $free:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::LanguageDefinition = $crate::LanguageDefinition {
                size: ::std::mem::size_of::<$crate::LanguageDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                api_major: $api_major,
                api_minor: $api_minor,
                validate: Some($validate),
                compile_scalar: None,
                call_scalar: None,
                compile_table: None,
                call_table: None,
                open_table: None,
                next_table: None,
                free_cursor: None,
                compile_procedure: None,
                call_procedure: None,
                compile_trigger: Some($compile),
                call_trigger: Some($call),
                compile_inline: None,
                call_inline: None,
                free_program: Some($free),
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

#[macro_export]
macro_rules! amphi_language_inline {
    ($module:ident, $name:literal, $api_major:expr, $api_minor:expr, $validate:path, $compile:path, $call:path, $free:path) => {
        pub mod $module {
            use super::*;
            pub static NAME: &[u8] = concat!($name, "\0").as_bytes();
            pub static DEFINITION: $crate::LanguageDefinition = $crate::LanguageDefinition {
                size: ::std::mem::size_of::<$crate::LanguageDefinition>() as u32,
                name: NAME.as_ptr().cast(),
                name_len: (NAME.len() - 1) as u32,
                api_major: $api_major,
                api_minor: $api_minor,
                validate: Some($validate),
                compile_scalar: None,
                call_scalar: None,
                compile_table: None,
                call_table: None,
                open_table: None,
                next_table: None,
                free_cursor: None,
                compile_procedure: None,
                call_procedure: None,
                compile_trigger: None,
                call_trigger: None,
                compile_inline: Some($compile),
                call_inline: Some($call),
                free_program: Some($free),
                state: ::std::ptr::null_mut(),
            };
        }
    };
}

pub fn register_hooks(
    host: *const Host,
    loader: *mut Loader,
    hooks: &[(&'static [u8], u32, HookFn)],
) -> c_int {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the engine owns a valid host table for the duration of initialization.
    let host = unsafe { &*host };
    let Some(register) = host.register_hook else {
        return -1;
    };
    for (name, version, callback) in hooks {
        if register(
            loader,
            name.as_ptr().cast(),
            *version,
            *callback,
            std::ptr::null_mut(),
        ) != 0
        {
            return -1;
        }
    }
    0
}

#[macro_export]
macro_rules! amphi_type {
    ($module:ident, $name:literal) => {
        pub mod $module {
            pub const NAME: &str = $name;
            pub const ABI_V1: u32 = $crate::ABI_V1;
        }
    };
}

#[macro_export]
macro_rules! amphi_operator {
    ($module:ident, $name:literal, $left:literal, $right:literal, $return:literal) => {
        pub mod $module {
            pub const NAME: &str = $name;
            pub const LEFT_TYPE: &str = $left;
            pub const RIGHT_TYPE: &str = $right;
            pub const RETURN_TYPE: &str = $return;
            pub const ABI_V1: u32 = $crate::ABI_V1;
        }
    };
}

pub mod testing {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Debug)]
    pub struct Host {
        functions: BTreeMap<String, &'static FunctionDefinition>,
    }

    impl Host {
        pub fn new() -> Self {
            Self {
                functions: BTreeMap::new(),
            }
        }

        pub fn with_functions(definitions: &[&'static FunctionDefinition]) -> Self {
            let mut host = Self::new();
            for definition in definitions {
                // SAFETY: SDK definitions contain a static NUL-terminated name.
                let name = unsafe { CStr::from_ptr(definition.name) }
                    .to_string_lossy()
                    .into_owned();
                host.functions.insert(name, *definition);
            }
            host
        }

        pub fn call_text(&self, name: &str, input: &str) -> Result<String> {
            let definition = self
                .functions
                .get(name)
                .ok_or_else(|| Error::new("42883", "test host function is not registered"))?;
            let bytes = input.as_bytes();
            let argument = Value {
                tag: TEXT,
                type_oid: 25,
                value: ValueUnion {
                    buffer: Buffer {
                        ptr: bytes.as_ptr(),
                        len: bytes.len(),
                    },
                },
            };
            let mut output = Value {
                tag: NULL,
                type_oid: 0,
                value: ValueUnion { int8: 0 },
            };
            let mut error = ErrorBuffer {
                sqlstate: [0; 6],
                message: [0; 512],
            };
            let status = unsafe {
                (definition.call)(&argument, 1, &mut output, &mut error, std::ptr::null_mut())
            };
            if status != 0 {
                return Err(Error::new(
                    c_string(&error.sqlstate),
                    c_string(&error.message),
                ));
            }
            String::decode(&output)
        }
    }

    impl Default for Host {
        fn default() -> Self {
            Self::new()
        }
    }

    fn c_string<const N: usize>(bytes: &[c_char; N]) -> String {
        let length = bytes.iter().position(|byte| *byte == 0).unwrap_or(N);
        bytes[..length]
            .iter()
            .map(|byte| *byte as u8 as char)
            .collect()
    }
}

pub mod prelude {
    pub use crate::{
        ABI_V1, AbiValue, BOOL, BYTES, Bool, Buffer, Bytes, DOC, Doc, Error, ErrorBuffer, FLOAT8,
        Float8, FunctionDefinition, FunctionFn, Host, Int8, Loader, Result, TEXT, Text, Value,
        ValueUnion, catch_function, decode_arg, encode_result, register_functions, write_error,
    };
    pub use crate::{
        CommandContext, CommandDefinition, CommandFn, CommandHostRequest, CommandHostService, EXT,
        ExternalInvokeRequest, ExternalInvokeService, FUNCTION_HOST_V1, FunctionHostRequest,
        FunctionHostService, LANGUAGE_HOST_V1, LanguageCallInlineFn, LanguageCallProcedureFn,
        LanguageCallScalarFn, LanguageCallTableFn, LanguageCallTriggerFn, LanguageCompileInlineFn,
        LanguageCompileProcedureFn, LanguageCompileScalarFn, LanguageCompileTableFn,
        LanguageCompileTriggerFn, LanguageDefinition, LanguageFreeCursorFn, LanguageFreeProgramFn,
        LanguageHostRequest, LanguageHostService, LanguageNextTableFn, LanguageOpenTableFn,
        LanguageValidateFn, command_host_call, command_host_json, function_host_json,
        invoke_external, language_host, language_host_json, register_command, register_commands,
        register_language, register_providers, register_type,
    };
    pub use crate::{
        ProviderBatch, ProviderColumn, ProviderDefinition, ProviderExportRequest,
        ProviderInvokeRequest, ProviderNextBatchFn, ProviderOption, ProviderRelation,
        ProviderValue, TypeCompareFn, TypeDefinition, TypeInputFn, TypeRecvFn, TypeValueFn,
        encode_provider_batch, provider_buffer, provider_buffer_string, provider_options,
        provider_relation, provider_relation_columns, provider_set_error, provider_set_handle,
        provider_state_drop, provider_state_mut, provider_state_new, provider_write_batch,
    };
    pub use crate::{
        amphi_command, amphi_extension, amphi_function, amphi_hook, amphi_language,
        amphi_language_inline, amphi_language_procedure, amphi_language_scalar,
        amphi_language_table, amphi_language_table_cursor, amphi_language_trigger, amphi_operator,
        amphi_provider, amphi_type,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    amphi_function!(
        slugify_abi,
        pub fn slugify(value: Text) -> Text {
            Ok(value
                .to_lowercase()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join("-"))
        }
    );

    #[test]
    fn fake_host_calls_macro_generated_function_without_engine() {
        let host = testing::Host::with_functions(&[&slugify_abi::DEFINITION]);
        assert_eq!(host.call_text("slugify", "Olá Mundo").unwrap(), "olá-mundo");
    }

    #[test]
    fn macro_definition_has_the_c_abi_signature() {
        assert_eq!(slugify_abi::DEFINITION.arg_count, 1);
        assert_eq!(slugify_abi::DEFINITION.return_type, 25);
        assert_eq!(
            slugify_abi::DEFINITION.size as usize,
            std::mem::size_of::<FunctionDefinition>()
        );
        assert_eq!(ABI_V1, 1);
    }

    #[test]
    fn language_host_v1_exposes_the_stable_operation_vocabulary() {
        assert_eq!(LANGUAGE_HOST_V1, 1);
        assert_eq!(language_host::BIND_SQL, "bind_sql");
        assert_eq!(language_host::CATALOG, "catalog");
        assert_eq!(language_host::EXECUTE_QUERY, "execute_query");
        assert_eq!(language_host::TRANSACTION, "transaction");
        assert_eq!(language_host::CHECK_CANCEL, "check_cancel");
    }
}
