idf_component_register(SRCS "bootloader_start.c"
                    REQUIRES bootloader bootloader_support common spi_flash)

# Use the default linker scripts
idf_build_get_property(scripts BOOTLOADER_LINKER_SCRIPT)
target_linker_script(${COMPONENT_LIB} INTERFACE "${scripts}")

# Each image that ESP-IDF loads goes through __wrap_bootloader_load_image in bootloader_start.c.
target_link_options(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=bootloader_load_image")
