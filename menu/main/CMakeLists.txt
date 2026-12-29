set(put_back)
if(ISW_PUT_BACK)
    set(put_back "put_back.c")
endif()
idf_component_register(SRCS "menu_main.c" ${put_back} "keys.c" "slots.c" "screen/screen.c" "screen/words.c"
                            "panel/panel.c" "panel/wires.c" "panel/uc8179.c" "panel/uc8279.c" "panel/ssd1677.c"
                       PRIV_INCLUDE_DIRS "."
                       EMBED_TXTFILES "../../profiles/firmwares.txt"
                       PRIV_REQUIRES common bootloader_support esp_partition app_update esp_driver_gpio esp_driver_spi esp_hw_support)
target_compile_definitions(${COMPONENT_LIB} PRIVATE "ISW_BOARD_FILE=\"${ISW_BOARD}\"")
foreach(what ISW_PUT_BACK ISW_CARD_TRIAL)
    if(${what})
        target_link_libraries(${COMPONENT_LIB} PRIVATE idf::card)
        target_compile_definitions(${COMPONENT_LIB} PRIVATE ${what}=1)
    endif()
endforeach()
