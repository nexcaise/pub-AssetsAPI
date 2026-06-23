#pragma once
/*
  Indonesia: Header ini dipakai untuk memanggil API AssetsAPI dari C/C++.
  English  : This header is used to call the AssetsAPI functions from C/C++.
*/

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
  Indonesia: Sumber asset. Pilih dari resource pack atau file eksternal.
  English  : Asset source. Choose between resource pack or external file.
*/
typedef enum AssetsApiSource {
    ASSETSAPI_SOURCE_RESOURCE_PACK = 0,
    ASSETSAPI_SOURCE_EXTERNAL = 1,
} AssetsApiSource;

/*
  Indonesia: Mode blokir asset.
  English  : Asset blocking mode.
*/
typedef enum AssetsApiBlockMode {
    ASSETSAPI_BLOCK_NULL = 0,
    ASSETSAPI_BLOCK_EMPTY = 1,
} AssetsApiBlockMode;

/*
  Indonesia: Tambah rule folder.
  English  : Add a folder rule.
*/
bool assetsapi_add_folder_resource_pack(const char* apk, const char* pack, bool recursive);
bool assetsapi_add_folder_external(const char* apk, const char* pack, bool recursive);

/*
  Indonesia: Ubah atau tambahkan rule folder.
  English  : Replace or add a folder rule.
*/
bool assetsapi_set_folder_resource_pack(const char* apk, const char* pack, bool recursive);
bool assetsapi_set_folder_external(const char* apk, const char* pack, bool recursive);

/*
  Indonesia: Tambah rule file.
  English  : Add a file rule.
*/
bool assetsapi_add_file_resource_pack(const char* apk, const char* pack);
bool assetsapi_add_file_external(const char* apk, const char* pack);

/*
  Indonesia: Ubah atau tambahkan rule file.
  English  : Replace or add a file rule.
*/
bool assetsapi_set_file_resource_pack(const char* apk, const char* pack);
bool assetsapi_set_file_external(const char* apk, const char* pack);

/*
  Indonesia: Tambah asset dari bytes mentah di C/C++.
  English  : Add an asset from raw bytes in C/C++.
*/
bool assetsapi_add_memory_asset(const char* apk, const uint8_t* data, size_t len);
bool assetsapi_set_memory_asset(const char* apk, const uint8_t* data, size_t len);

/*
  Indonesia: Tambah atau ubah rule blokir.
  English  : Add or replace a blocking rule.
*/
bool assetsapi_add_block_asset(const char* apk, bool recursive, uint32_t mode);
bool assetsapi_set_block_asset(const char* apk, bool recursive, uint32_t mode);

/*
  Indonesia: Hapus semua rule dengan nama apk yang sama.
  English  : Remove all rules with the same apk path.
*/
bool assetsapi_remove_asset(const char* apk);

/*
  Indonesia: Hapus semua rule.
  English  : Clear all rules.
*/
void assetsapi_clear_rules(void);

/*
  Indonesia: Kembalikan rule ke default bawaan.
  English  : Reset rules to built-in defaults.
*/
void assetsapi_reset_rules(void);

#ifdef __cplusplus
} // extern "C"
#endif
