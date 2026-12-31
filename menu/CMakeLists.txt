cmake_minimum_required(VERSION 3.16)

# What the loader and the menu app share.
set(EXTRA_COMPONENT_DIRS "${CMAKE_CURRENT_LIST_DIR}/../common" "${CMAKE_CURRENT_LIST_DIR}/freeink")

# The reader that the app is for: a folder of profiles/. -DISW_READER=<folder> builds for another one, in a folder of its own (-B).
if(NOT ISW_READER)
    set(ISW_READER "xteink-x4-pro")
endif()
set(ISW_PROFILE "${CMAKE_CURRENT_LIST_DIR}/../profiles/${ISW_READER}")
if(NOT EXISTS "${ISW_PROFILE}/reader.toml")
    message(FATAL_ERROR "profiles/ has no reader in the folder ${ISW_READER}")
endif()
include("${ISW_PROFILE}/freeink.cmake")
include("${ISW_PROFILE}/touch.cmake")
file(STRINGS "${ISW_PROFILE}/reader.toml" ISW_MODEL REGEX "^model = " LIMIT_COUNT 1)
string(REGEX REPLACE "^model = \"(.*)\"$" "\\1" ISW_MODEL "${ISW_MODEL}")

# Its pins. -DISW_BOARD=<file> is for a test that changes some of them.
if(NOT ISW_BOARD)
    set(ISW_BOARD "${ISW_PROFILE}/pins.h")
endif()

# The generated settings are build output. sdkconfig.defaults is the file to edit, and the table is that of the reader.
set(SDKCONFIG "${CMAKE_BINARY_DIR}/sdkconfig")
file(CONFIGURE OUTPUT "${CMAKE_BINARY_DIR}/reader.defaults" @ONLY
     CONTENT "CONFIG_PARTITION_TABLE_CUSTOM_FILENAME=\"../profiles/${ISW_READER}/partitions.csv\"\n")
set(SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/sdkconfig.defaults;${CMAKE_BINARY_DIR}/reader.defaults")
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
idf_build_set_property(MINIMAL_BUILD ON)

# Two builds with card/. A menu app for a reader has nothing of it yet: how long a write takes there and what it does to the
# battery is not known. See ISW-10.
#   -DISW_PUT_BACK=1    the menu offers to put a firmware back that an update overwrote
#   -DISW_CARD_TRIAL=1  for tests/emulator only: writes a slot from the card without a question
if(ISW_PUT_BACK OR ISW_CARD_TRIAL)
    list(APPEND EXTRA_COMPONENT_DIRS "${CMAKE_CURRENT_LIST_DIR}/card")
    set(COMPONENTS main card)
    list(APPEND SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/card/sdkconfig.defaults")
endif()
project(inkswitch_menu)
