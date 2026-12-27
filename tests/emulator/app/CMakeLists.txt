# A test app for the emulator, built twice: -DISW_APP_NAME=one and -DISW_APP_NAME=two.
cmake_minimum_required(VERSION 3.16)

if(NOT ISW_APP_NAME)
    message(FATAL_ERROR "Name the app: idf.py -DISW_APP_NAME=one ...")
endif()
set(SDKCONFIG "${CMAKE_BINARY_DIR}/sdkconfig")
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
idf_build_set_property(MINIMAL_BUILD ON)
project(isw_test_${ISW_APP_NAME})
