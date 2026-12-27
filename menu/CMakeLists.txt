cmake_minimum_required(VERSION 3.16)

# The generated settings are build output. sdkconfig.defaults is the file to edit.
set(SDKCONFIG "${CMAKE_BINARY_DIR}/sdkconfig")
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
idf_build_set_property(MINIMAL_BUILD ON)
project(inkswitch_menu)
