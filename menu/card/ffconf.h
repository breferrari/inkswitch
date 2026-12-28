#pragma once

// The settings of FatFs R0.15 for the menu app: it reads FAT16, FAT32 and exFAT, with long names, and cannot write.
#define FFCONF_DEF 80286 // the revision of ff.c that these are for

#define FF_FS_READONLY 1
#define FF_FS_MINIMIZE 2 // no folders are listed, and no file is looked up without opening it
#define FF_FS_EXFAT 1
#define FF_USE_LFN 1 // with a buffer that is not on the stack
#define FF_MAX_LFN 255
#define FF_LFN_UNICODE 2 // names are UTF-8
#define FF_LFN_BUF 255
#define FF_SFN_BUF 12
#define FF_CODE_PAGE 437

#define FF_VOLUMES 1
#define FF_MIN_SS 512
#define FF_MAX_SS 512
#define FF_LBA64 0
#define FF_FS_NORTC 1
#define FF_NORTC_MON 1
#define FF_NORTC_MDAY 1
#define FF_NORTC_YEAR 2022

// What is left out.
#define FF_USE_FIND 0
#define FF_USE_MKFS 0
#define FF_USE_FASTSEEK 0
#define FF_USE_EXPAND 0
#define FF_USE_CHMOD 0
#define FF_USE_LABEL 0
#define FF_USE_FORWARD 0
#define FF_USE_STRFUNC 0
#define FF_PRINT_LLI 0
#define FF_PRINT_FLOAT 0
#define FF_STRF_ENCODE 3
#define FF_USE_TRIM 0
#define FF_USE_DYN_BUFFER 0
#define FF_FS_RPATH 0
#define FF_FS_TINY 0
#define FF_FS_NOFSINFO 0
#define FF_FS_LOCK 0
#define FF_FS_REENTRANT 0
#define FF_STR_VOLUME_ID 0
#define FF_MULTI_PARTITION 0
#define FF_MIN_GPT 0x10000000
