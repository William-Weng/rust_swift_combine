#ifndef CAESAR_RUST_H
#define CAESAR_RUST_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Caesar Cipher加密函式庫
char* caesar_encrypt(const char* input, uint8_t shift);

/// 釋放由caesar_encrypt分配的記憶體
void caesar_free(char* ptr);

#ifdef __cplusplus
}
#endif

#endif
