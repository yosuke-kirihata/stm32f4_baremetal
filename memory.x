/* STM32F401RE メモリレイアウト */
MEMORY
{
    FLASH : ORIGIN = 0x08000000, LENGTH = 256K
    RAM   : ORIGIN = 0x20000000, LENGTH = 64K
}

/* スタックポインタの初期値 */
_stack_start = ORIGIN(RAM) + LENGTH(RAM);
