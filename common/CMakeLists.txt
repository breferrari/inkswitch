# The same files as an ESP-IDF component, for the loader and the menu app. The Makefile tests them on a computer.
file(GLOB sources ${CMAKE_CURRENT_LIST_DIR}/src/*.c)
idf_component_register(SRCS ${sources} INCLUDE_DIRS include)
