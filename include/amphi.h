#ifndef AMPHI_SDK_H
#define AMPHI_SDK_H

#include <stddef.h>
#include <stdint.h>

#define AMPHI_ABI_V1 1u
#define AMPHI_LANGUAGE_HOST_V1 1u
#define AMPHI_FUNCTION_HOST_V1 1u
#define AMPHI_LANGUAGE_OP_BIND_SQL "bind_sql"
#define AMPHI_LANGUAGE_OP_BIND_SQL_COMMAND "bind_sql_command"
#define AMPHI_LANGUAGE_OP_CATALOG "catalog"
#define AMPHI_LANGUAGE_OP_EXECUTE_SCALAR "execute_scalar"
#define AMPHI_LANGUAGE_OP_EXECUTE_SQL "execute_sql"
#define AMPHI_LANGUAGE_OP_EXECUTE_QUERY "execute_query"
#define AMPHI_LANGUAGE_OP_EXECUTE_COMMAND "execute_command"
#define AMPHI_LANGUAGE_OP_FUNCTION_SAVEPOINT "function_savepoint"
#define AMPHI_LANGUAGE_OP_FUNCTION_RELEASE_SAVEPOINT "function_release_savepoint"
#define AMPHI_LANGUAGE_OP_FUNCTION_ROLLBACK_SAVEPOINT "function_rollback_savepoint"
#define AMPHI_LANGUAGE_OP_TRANSACTION "transaction"
#define AMPHI_LANGUAGE_OP_START_INLINE "start_inline"
#define AMPHI_LANGUAGE_OP_TRANSACTION_LEVEL "transaction_level"
#define AMPHI_LANGUAGE_OP_RESOURCE "resource"
#define AMPHI_LANGUAGE_OP_CHECK_CANCEL "check_cancel"
#define AMPHI_LANGUAGE_OP_NOTICE "notice"
typedef struct amphi_loader amphi_loader;
typedef struct { char sqlstate[6]; char message[512]; } amphi_error;
typedef enum { AMPHI_NULL, AMPHI_BOOL, AMPHI_INT8, AMPHI_FLOAT8, AMPHI_TEXT, AMPHI_BYTES, AMPHI_EXT } amphi_tag;
typedef struct {
    amphi_tag tag;
    uint32_t type_oid;
    union { int32_t b; int64_t i8; double f8; struct { const uint8_t *ptr; size_t len; } buf; } v;
} amphi_value;

typedef int32_t (*amphi_function_fn)(const amphi_value *args, size_t nargs,
                                     amphi_value *result, amphi_error *error, void *state);
typedef struct {
    uint32_t size;
    const char *name;
    uint32_t name_len;
    uint32_t arg_count;
    const uint32_t *arg_types;
    uint32_t return_type;
    uint32_t flags;
    amphi_function_fn call;
    void *state;
    const char *const *arg_type_names;
    const char *return_type_name;
} amphi_function_def;
typedef int32_t (*amphi_type_value_fn)(const amphi_value *, amphi_value *, amphi_error *, void *);
typedef int32_t (*amphi_type_input_fn)(const uint8_t *, size_t, amphi_value *, amphi_error *, void *);
typedef int32_t (*amphi_type_compare_fn)(const amphi_value *, const amphi_value *, int32_t *, amphi_error *, void *);
typedef struct {
    uint32_t size; const char *name; uint32_t name_len; uint32_t width;
    amphi_type_input_fn input; amphi_type_value_fn output; amphi_type_value_fn send;
    amphi_type_input_fn recv; amphi_type_compare_fn compare; amphi_type_value_fn encode_key;
    void *state;
} amphi_type_def;
typedef struct {
    uint32_t size;
    const char *name;
    uint32_t name_len;
    const char *left_type;
    const char *right_type;
    const char *return_type;
} amphi_operator_def;
typedef int32_t (*amphi_hook_fn)(void *ctx, const void *payload, void *state);
typedef struct { const uint8_t *ptr; size_t len; } amphi_buffer;
typedef struct { amphi_buffer name; amphi_buffer value; } amphi_provider_option;
typedef struct { amphi_buffer name; uint32_t type_oid; } amphi_provider_column;
typedef struct {
    amphi_buffer server, name, schema;
    const amphi_provider_option *server_options; size_t server_option_count;
    const amphi_provider_option *table_options; size_t table_option_count;
    const amphi_provider_column *columns; size_t column_count;
} amphi_provider_relation;
typedef struct { const uint8_t *ptr; size_t len; } amphi_provider_batch;
typedef struct {
    amphi_buffer target; const amphi_provider_option *options; size_t option_count;
    uint64_t relation; uint64_t parent; amphi_buffer idempotency_key;
} amphi_provider_export_request;
typedef int32_t (*amphi_provider_validate_fn)(const amphi_provider_option *, size_t, amphi_error *);
typedef int32_t (*amphi_provider_open_fn)(const amphi_provider_relation *, void **, amphi_error *);
typedef int32_t (*amphi_provider_next_batch_fn)(void *, size_t, amphi_provider_batch *, amphi_error *);
typedef void (*amphi_provider_close_fn)(void *);
typedef int32_t (*amphi_provider_open_export_fn)(const amphi_provider_export_request *, void **, amphi_error *);
typedef int32_t (*amphi_provider_write_export_fn)(void *, const amphi_provider_batch *, amphi_error *);
typedef int32_t (*amphi_provider_progress_fn)(void *, uint64_t *, uint64_t *, uint8_t *);
typedef int32_t (*amphi_provider_finish_export_fn)(void *, amphi_error *);
typedef struct {
    amphi_buffer operation;
    amphi_buffer request;
    const amphi_provider_option *options;
    size_t option_count;
} amphi_provider_invoke_request;
typedef int32_t (*amphi_provider_invoke_fn)(const amphi_provider_invoke_request *, amphi_buffer *, amphi_error *);
typedef struct {
    uint32_t size; const char *name; uint32_t name_len;
    amphi_provider_validate_fn validate_connection;
    amphi_provider_validate_fn validate_server;
    amphi_provider_validate_fn validate_table;
    amphi_provider_open_fn open;
    amphi_provider_next_batch_fn next_batch;
    amphi_provider_close_fn close;
    amphi_provider_open_export_fn open_export;
    amphi_provider_write_export_fn write_export;
    amphi_provider_progress_fn progress;
    amphi_provider_finish_export_fn finish_export;
    amphi_provider_invoke_fn invoke;
} amphi_provider_def;
typedef struct {
    amphi_buffer package, namespace, database, session_user, current_user;
    uint8_t is_admin;
    uint8_t explicit_transaction;
} amphi_command_context;
typedef int32_t (*amphi_command_fn)(const amphi_command_context *, amphi_buffer,
                                    amphi_error *, void *);
typedef struct {
    uint32_t size;
    const char *namespace;
    uint32_t namespace_len;
    uint8_t requires_admin;
    amphi_command_fn call;
    void *state;
} amphi_command_def;
typedef struct {
    const amphi_command_context *context;
    amphi_buffer operation;
    amphi_buffer request;
} amphi_command_host_request;
typedef int32_t (*amphi_command_host_call_fn)(const amphi_command_host_request *,
                                               amphi_buffer *, amphi_error *);
typedef struct {
    uint32_t size;
    uint32_t version;
    amphi_command_host_call_fn call;
} amphi_command_host_service;
typedef int32_t (*amphi_language_validate_fn)(amphi_buffer body, amphi_error *error, void *state);
typedef int32_t (*amphi_language_compile_scalar_fn)(amphi_buffer source, void **program, amphi_error *error, void *state);
typedef int32_t (*amphi_language_call_scalar_fn)(void *program, amphi_buffer args, amphi_buffer *result, amphi_error *error, void *state);
typedef amphi_language_compile_scalar_fn amphi_language_compile_table_fn;
typedef amphi_language_call_scalar_fn amphi_language_call_table_fn;
typedef int32_t (*amphi_language_open_table_fn)(void *program, amphi_buffer args, void **cursor, amphi_error *error, void *state);
typedef int32_t (*amphi_language_next_table_fn)(void *cursor, amphi_buffer *row, amphi_error *error, void *state);
typedef void (*amphi_language_free_cursor_fn)(void *cursor, void *state);
typedef amphi_language_compile_scalar_fn amphi_language_compile_procedure_fn;
typedef amphi_language_call_scalar_fn amphi_language_call_procedure_fn;
typedef amphi_language_compile_scalar_fn amphi_language_compile_trigger_fn;
typedef int32_t (*amphi_language_call_trigger_fn)(void *program, amphi_buffer event, amphi_buffer old_row, amphi_buffer new_row, amphi_buffer *result, amphi_error *error, void *state);
typedef amphi_language_compile_scalar_fn amphi_language_compile_inline_fn;
typedef int32_t (*amphi_language_call_inline_fn)(void *program, amphi_buffer *result, amphi_error *error, void *state);
typedef void (*amphi_language_free_program_fn)(void *program, void *state);
typedef struct {
    uint32_t size;
    const char *name;
    uint32_t name_len;
    uint16_t api_major;
    uint16_t api_minor;
    amphi_language_validate_fn validate;
    amphi_language_compile_scalar_fn compile_scalar;
    amphi_language_call_scalar_fn call_scalar;
    amphi_language_compile_table_fn compile_table;
    amphi_language_call_table_fn call_table;
    amphi_language_open_table_fn open_table;
    amphi_language_next_table_fn next_table;
    amphi_language_free_cursor_fn free_cursor;
    amphi_language_compile_procedure_fn compile_procedure;
    amphi_language_call_procedure_fn call_procedure;
    amphi_language_compile_trigger_fn compile_trigger;
    amphi_language_call_trigger_fn call_trigger;
    amphi_language_compile_inline_fn compile_inline;
    amphi_language_call_inline_fn call_inline;
    amphi_language_free_program_fn free_program;
    void *state;
} amphi_language_def;
typedef struct { amphi_buffer operation; amphi_buffer request; } amphi_language_host_request;
typedef int32_t (*amphi_language_host_call_fn)(const amphi_language_host_request *, amphi_buffer *, amphi_error *);
typedef struct { uint32_t size; uint32_t version; amphi_language_host_call_fn call; } amphi_language_host_service;
typedef struct { amphi_buffer operation; amphi_buffer request; } amphi_function_host_request;
typedef int32_t (*amphi_function_host_call_fn)(const amphi_function_host_request *, amphi_buffer *, amphi_error *);
typedef struct { uint32_t size; uint32_t version; amphi_function_host_call_fn call; } amphi_function_host_service;
typedef struct amphi_host {
    uint32_t abi_version;
    uint32_t size;
    void *(*alloc)(size_t n);
    void (*free)(void *p);
    void (*set_error)(amphi_error *err, const char *sqlstate, const char *msg);
    int32_t (*register_type)(amphi_loader *, const amphi_type_def *def);
    int32_t (*register_function)(amphi_loader *, const amphi_function_def *def);
    int32_t (*register_operator)(amphi_loader *, const amphi_operator_def *def);
    const void *(*get_service)(const char *name, uint32_t version);
    int32_t (*register_hook)(amphi_loader *, const char *name, uint32_t version, amphi_hook_fn fn, void *state);
    int32_t (*register_provider)(amphi_loader *, const amphi_provider_def *def);
    int32_t (*register_command)(amphi_loader *, const amphi_command_def *def);
    int32_t (*register_language)(amphi_loader *, const amphi_language_def *def);
} amphi_host;

uint32_t amphi_abi_version(void);
int32_t amphi_extension_init(const amphi_host *host, amphi_loader *loader);
void amphi_extension_fini(void);

#endif
