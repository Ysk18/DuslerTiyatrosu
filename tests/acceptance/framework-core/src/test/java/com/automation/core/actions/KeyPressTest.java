package com.automation.core.actions;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.pages.PageException;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;
import org.openqa.selenium.Keys;

class KeyPressTest {

    @ParameterizedTest
    @CsvSource({
        "Tab, TAB", "tab, TAB", "Enter, ENTER", "Escape, ESCAPE", "Esc, ESCAPE", "Space, SPACE",
        "Backspace, BACK_SPACE", "BACK_SPACE, BACK_SPACE", "Delete, DELETE", "Del, DELETE",
        "ArrowDown, ARROW_DOWN", "arrow-up, ARROW_UP", "Page Down, PAGE_DOWN", "Home, HOME", "F5, F5"
    })
    void namedKeys(String text, Keys expected) {
        KeyPress key = KeyPress.parse(text);

        assertThat(key.key()).isEqualTo(expected);
        assertThat(key.modifiers()).isEmpty();
    }

    @Test
    void singleCharacterIsTypedAsIs() {
        assertThat(KeyPress.parse("a").key()).isEqualTo("a");
        assertThat(KeyPress.parse(" / ").key()).isEqualTo("/");
        assertThat(KeyPress.parse("+").key()).isEqualTo("+");
    }

    @Test
    void combinationsHoldModifiersInOrder() {
        KeyPress shiftTab = KeyPress.parse("Shift+Tab");
        assertThat(shiftTab.modifiers()).containsExactly(Keys.SHIFT);
        assertThat(shiftTab.key()).isEqualTo(Keys.TAB);
        assertThat(shiftTab.describe()).isEqualTo("SHIFT+TAB");

        KeyPress ctrlShiftK = KeyPress.parse("Ctrl + Shift + k");
        assertThat(ctrlShiftK.modifiers()).containsExactly(Keys.CONTROL, Keys.SHIFT);
        assertThat(ctrlShiftK.key()).isEqualTo("k");
        assertThat(ctrlShiftK.describe()).isEqualTo("CONTROL+SHIFT+'k'");

        assertThat(KeyPress.parse("Cmd+a").modifiers()).containsExactly(Keys.COMMAND);
        assertThat(KeyPress.parse("Option+Enter").modifiers()).containsExactly(Keys.ALT);
        assertThat(KeyPress.parse("Meta+Enter").modifiers()).containsExactly(Keys.META);
    }

    @Test
    void unknownKeyListsTheNames() {
        assertThatThrownBy(() -> KeyPress.parse("Tabb"))
                .isInstanceOf(PageException.class)
                .hasMessageContaining("Unknown key 'Tabb'")
                .hasMessageContaining("Tab, Enter, Escape");
    }

    @Test
    void onlyModifiersCanBeHeld() {
        assertThatThrownBy(() -> KeyPress.parse("Tab+Enter"))
                .isInstanceOf(PageException.class)
                .hasMessageContaining("'Tab' in \"Tab+Enter\" is not a modifier key");
    }

    @Test
    void blankAndNullAreRefused() {
        assertThatThrownBy(() -> KeyPress.parse("  ")).isInstanceOf(PageException.class).hasMessageContaining("needs a key");
        assertThatThrownBy(() -> KeyPress.parse(null)).isInstanceOf(PageException.class);
        assertThatThrownBy(() -> KeyPress.parse("Shift+")).isInstanceOf(PageException.class);
    }

    @Test
    void modifiersListIsImmutable() {
        KeyPress key = new KeyPress(new java.util.ArrayList<>(List.of(Keys.SHIFT)), Keys.TAB);
        assertThatThrownBy(() -> key.modifiers().add(Keys.ALT)).isInstanceOf(UnsupportedOperationException.class);
    }
}
