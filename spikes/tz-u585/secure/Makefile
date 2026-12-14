# aegis TZ spike: secure image for the B-U585I-IOT02A. Run ./fetch-cube.sh once first.
#   make            step 2 image -> out/secure.elf        (clocks at reset default)
#   make STEP=3     step 3 image -> out-step3/secure.elf  (secure owns SYSCLK, MSIS 48 MHz)
# Uses the GNU Arm toolchain bundled with STM32CubeIDE unless CROSS is set.
CUBEIDE_GCC := $(lastword $(sort $(wildcard /Applications/STM32CubeIDE.app/Contents/Eclipse/plugins/com.st.stm32cube.ide.mcu.externaltools.gnu-tools-for-stm32.*/tools/bin/arm-none-eabi-gcc)))
CROSS ?= $(if $(CUBEIDE_GCC),$(patsubst %gcc,%,$(CUBEIDE_GCC)),arm-none-eabi-)
CC := $(CROSS)gcc
SIZE := $(CROSS)size

STEP ?= 2
CUBE := cube
ifeq ($(STEP),3)
OUT := out-step3
STEPDEF := -DSTEP3
else
OUT := out
STEPDEF :=
endif
CPU := -mcpu=cortex-m33 -mthumb -mfpu=fpv5-sp-d16 -mfloat-abi=hard
CFLAGS := $(CPU) -mcmse -std=gnu11 -Os -g3 -Wall -Wextra -ffunction-sections -fdata-sections \
  -DSTM32U585xx $(STEPDEF) -I. -I$(CUBE)/cmsis-u5/Include -I$(CUBE)/cmsis
LDFLAGS := $(CPU) -T secure.ld --specs=nano.specs --specs=nosys.specs -Wl,--gc-sections \
  -Wl,--cmse-implib -Wl,--out-implib=$(OUT)/secure_nsclib.o -Wl,-Map=$(OUT)/secure.map -Wl,--no-warn-rwx-segments -Wl,--wrap=SystemInit

SRCS := main.c secure_nsc.c debug_window.c $(CUBE)/cmsis-u5/Source/Templates/system_stm32u5xx_s.c
ASRCS := $(CUBE)/cmsis-u5/Source/Templates/gcc/startup_stm32u585xx.s
OBJS := $(patsubst %.c,$(OUT)/%.o,$(notdir $(SRCS))) $(patsubst %.s,$(OUT)/%.o,$(notdir $(ASRCS)))
vpath %.c . $(CUBE)/cmsis-u5/Source/Templates
vpath %.s $(CUBE)/cmsis-u5/Source/Templates/gcc

# Flash the ELF: a raw .bin would pad the gap up to the NSC region (~1 MB).
all: $(OUT)/secure.elf

$(OUT):
	mkdir -p $@
$(OUT)/%.o: %.c partition_stm32u585xx.h secure_nsc.h | $(OUT)
	$(CC) $(CFLAGS) -c $< -o $@
$(OUT)/%.o: %.s | $(OUT)
	$(CC) $(CPU) -c $< -o $@
$(OUT)/secure.elf: $(OBJS) secure.ld
	$(CC) $(OBJS) $(LDFLAGS) -o $@
	$(SIZE) $@
clean:
	rm -rf out out-step3
.PHONY: all clean
