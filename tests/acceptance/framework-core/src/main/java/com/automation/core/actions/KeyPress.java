package com.automation.core.actions;

import com.automation.core.pages.PageException;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import org.openqa.selenium.Keys;

/**
 * A key named in a step: {@code "Tab"}, {@code "Enter"}, {@code "Escape"}, {@code "ArrowDown"},
 * {@code "a"}, or a combination such as {@code "Shift+Tab"}. Names are Selenium {@link Keys} names,
 * case-insensitive, with or without {@code _}/{@code -}/spaces ({@code "Page Down"} = {@code PAGE_DOWN}),
 * plus the aliases {@code Esc}, {@code Ctrl}, {@code Cmd}, {@code Option}, {@code Del}, {@code Backspace}.
 *
 * @param modifiers keys held down while {@code key} is pressed, in the order given
 * @param key the key itself: a {@link Keys} value or a single character
 */
public record KeyPress(List<Keys> modifiers, CharSequence key) {

    private static final Map<String, Keys> NAMES = names();

    public KeyPress {
        modifiers = List.copyOf(modifiers);
    }

    /** Parses {@code "Tab"} or {@code "Shift+Tab"}; fails with the accepted names when unknown. */
    public static KeyPress parse(String text) {
        if (text == null || text.isBlank()) {
            throw new PageException("'I press' needs a key name, e.g. \"Tab\", \"Enter\" or \"Shift+Tab\"");
        }
        String trimmed = text.trim();
        if (trimmed.length() == 1) {
            return new KeyPress(List.of(), trimmed);
        }
        String[] parts = trimmed.split("\\+", -1);
        List<Keys> modifiers = new ArrayList<>();
        for (int i = 0; i < parts.length - 1; i++) {
            Keys modifier = named(parts[i], text);
            if (!isModifier(modifier)) {
                throw new PageException("'" + parts[i].trim() + "' in \"" + text + "\" is not a modifier key. Only "
                        + "Shift, Control (Ctrl), Alt (Option) and Meta (Command, Cmd) can be held with '+'.");
            }
            modifiers.add(modifier);
        }
        String last = parts[parts.length - 1].trim();
        CharSequence key = last.length() == 1 ? last : named(last, text);
        return new KeyPress(modifiers, key);
    }

    /** {@code Shift+TAB} style text for logs. */
    public String describe() {
        List<String> names = new ArrayList<>();
        modifiers.forEach(m -> names.add(m.name()));
        names.add(key instanceof Keys k ? k.name() : "'" + key + "'");
        return String.join("+", names);
    }

    private static Keys named(String part, String whole) {
        Keys key = NAMES.get(normalize(part));
        if (key == null) {
            throw new PageException("Unknown key '" + part.trim() + "' in \"" + whole + "\". Use a single character "
                    + "or a key name such as Tab, Enter, Escape, Space, Backspace, Delete, ArrowUp, ArrowDown, "
                    + "ArrowLeft, ArrowRight, Home, End, PageUp, PageDown, F1..F12, combined as \"Shift+Tab\".");
        }
        return key;
    }

    private static boolean isModifier(Keys key) {
        String name = key.name();
        return name.contains("SHIFT") || name.contains("CONTROL") || name.contains("ALT") || name.contains("COMMAND")
                || name.equals("META");
    }

    private static String normalize(String name) {
        return name.trim().replaceAll("[\\s_-]", "").toUpperCase(Locale.ROOT);
    }

    private static Map<String, Keys> names() {
        Map<String, Keys> names = new LinkedHashMap<>();
        for (Keys key : Keys.values()) {
            if (key != Keys.NULL) {
                names.putIfAbsent(normalize(key.name()), key);
            }
        }
        names.put("ESC", Keys.ESCAPE);
        names.put("CTRL", Keys.CONTROL);
        names.put("CMD", Keys.COMMAND);
        names.put("OPTION", Keys.ALT);
        names.put("DEL", Keys.DELETE);
        names.put("BACKSPACE", Keys.BACK_SPACE);
        return Collections.unmodifiableMap(names);
    }
}
