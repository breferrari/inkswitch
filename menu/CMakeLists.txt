cmake_minimum_required(VERSION 3.16)

# What the loader and the menu app share.
set(EXTRA_COMPONENT_DIRS "${CMAKE_CURRENT_LIST_DIR}/../common" "${CMAKE_CURRENT_LIST_DIR}/freeink")

# The generated settings are build output. sdkconfig.defaults is the file to edit.
set(SDKCONFIG "${CMAKE_BINARY_DIR}/sdkconfig")
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
idf_build_set_property(MINIMAL_BUILD ON)

# The pins of the reader. -DISW_BOARD=<file> builds with those of another one. The rest stays that of the X4 Pro.
if(NOT ISW_BOARD)
    set(ISW_BOARD "${CMAKE_CURRENT_LIST_DIR}/../profiles/xteink-x4-pro/pins.h")
endif()

# Which touch chip the reader has.
include("${CMAKE_CURRENT_LIST_DIR}/../profiles/xteink-x4-pro/touch.cmake")

# Two builds with card/. A menu app for a reader has nothing of it yet: how long a write takes there and what it does to the
# battery is not known. See ISW-10.
#   -DISW_PUT_BACK=1    the menu offers to put a firmware back that an update overwrote
#   -DISW_CARD_TRIAL=1  for tests/emulator only: writes a slot from the card without a question
if(ISW_PUT_BACK OR ISW_CARD_TRIAL)
    list(APPEND EXTRA_COMPONENT_DIRS "${CMAKE_CURRENT_LIST_DIR}/card")
    set(COMPONENTS main card)
    set(SDKCONFIG_DEFAULTS "${CMAKE_CURRENT_LIST_DIR}/sdkconfig.defaults;${CMAKE_CURRENT_LIST_DIR}/card/sdkconfig.defaults")
endif()
project(inkswitch_menu)
