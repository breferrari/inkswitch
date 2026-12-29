# The display part of freeink-sdk, with the drivers that the reader's profile names. sdk/ is a git
# submodule: see README.md.
if(NOT EXISTS "${CMAKE_CURRENT_LIST_DIR}/sdk/idf")
    message(FATAL_ERROR "freeink-sdk is missing. Run: git submodule update --init")
endif()
include("${CMAKE_CURRENT_LIST_DIR}/../../profiles/xteink-x4-pro/freeink.cmake")
set(display "sdk/libs/display/FreeInkDisplay")
list(TRANSFORM ISW_FREEINK_DRIVERS PREPEND "${display}/src/driver/" OUTPUT_VARIABLE drivers)
list(TRANSFORM drivers APPEND ".cpp")
idf_component_register(SRCS "stored_voltage.cpp" "sdk/idf/src/ArduinoCompat.cpp" "${display}/src/FreeInkDisplay.cpp"
                            "${display}/src/bus/EpdBus.cpp" ${drivers}
                       INCLUDE_DIRS "sdk/idf/include" "sdk/libs/hardware/BoardConfig/include" "${display}/include"
                       PRIV_INCLUDE_DIRS "${display}/src"
                       REQUIRES esp_driver_gpio esp_driver_spi esp_timer heap
                       PRIV_REQUIRES esp_pm)
# One frame and not two: the panel keeps the one before.
target_compile_definitions(${COMPONENT_LIB} PUBLIC FREEINK_DEVICE_${ISW_FREEINK_DEVICE}=1 EINK_DISPLAY_SINGLE_BUFFER_MODE=1)
target_compile_options(${COMPONENT_LIB} PUBLIC $<$<COMPILE_LANGUAGE:CXX>:-std=gnu++2a> PRIVATE -w) # not our warnings
