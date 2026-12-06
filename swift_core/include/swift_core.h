/*
 * swift_core.h — C ABI exposed by the swift_core Rust static library.
 *
 * All strings are UTF-8, null-terminated. Pointers returned as `char*` via an
 * out parameter transfer ownership to the caller and MUST be freed with
 * swift_core_free_string(). Numeric return codes are 0 on success, non-zero
 * on failure; when an err_out parameter is supplied the error message is
 * written there (also transfers ownership).
 */

#ifndef SWIFT_CORE_H
#define SWIFT_CORE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Free a string previously handed back by swift_core_*. Safe on NULL. */
void   swift_core_free_string(char* ptr);

/* One-time init. Pass UTF-8 directories or NULL for platform defaults. */
int32_t swift_core_init(const char* app_data_dir,
                        const char* logs_dir);

/* ---- PsyNet proxy ----------------------------------------------------- */
int32_t  swift_core_proxy_start(char** err_out);
void     swift_core_proxy_stop(int32_t revert_hosts);
int32_t  swift_core_proxy_is_running(void);
uint16_t swift_core_proxy_broker_port(void);

/* ---- Item spawner ----------------------------------------------------- */
/* slot_index < 0 skips equipping; base_product_id <= 0 picks the default. */
int32_t swift_core_spawn_item(int32_t product_id,
                              int32_t paint_id,
                              int32_t slot_index,
                              int32_t base_product_id,
                              char**  record_json_out,
                              char**  err_out);

int32_t swift_core_remove_spawn(int32_t product_id,
                                char**  err_out);

/* Returns the proxy's learned network-event log as JSON (never NULL). */
char*   swift_core_inventory_json(void);

/* ---- Prepatched UPK sync (GitHub Releases) --------------------------- */
int32_t swift_core_prepatched_sync(const char* game_dir,
                                   int32_t     force,
                                   char**      err_out);

/* ---- Logging --------------------------------------------------------- */
void    swift_core_log_event(const char* msg);

#ifdef __cplusplus
}
#endif

#endif /* SWIFT_CORE_H */
