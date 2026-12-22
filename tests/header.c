#include "amphi.h"

#include <stddef.h>

_Static_assert(AMPHI_ABI_V1 == 1u, "ABI v1 constant changed");
_Static_assert(AMPHI_LANGUAGE_HOST_V1 == 1u, "language host v1 constant changed");
_Static_assert(sizeof(amphi_error) >= 518, "error buffer must retain v1 capacity");
_Static_assert(offsetof(amphi_function_def, size) == 0, "function size prefix moved");
_Static_assert(offsetof(amphi_host, abi_version) == 0, "host version prefix moved");

int main(void) {
    amphi_function_def function = {0};
    amphi_host host = {0};
    function.size = (uint32_t)sizeof(function);
    host.abi_version = AMPHI_ABI_V1;
    host.size = (uint32_t)sizeof(host);
    return function.size == 0 || host.size == 0;
}
