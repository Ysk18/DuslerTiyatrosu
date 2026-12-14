package com.automation.core.steps;

import static org.assertj.core.api.Assertions.assertThatCode;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.config.Platform;
import com.automation.core.pages.PageException;
import org.junit.jupiter.api.Test;

class StepGuardsTest {

    @Test
    void webStepsRunOnWeb() {
        assertThatCode(() -> StepGuards.requireWeb(Platform.WEB, "I go back in the browser")).doesNotThrowAnyException();
    }

    @Test
    void webStepsFailOnMobileWithAHint() {
        for (Platform mobile : new Platform[] {Platform.ANDROID, Platform.IOS}) {
            assertThatThrownBy(() -> StepGuards.requireWeb(mobile, "I press \"Tab\""))
                    .isInstanceOf(PageException.class)
                    .hasMessageContaining("'I press \"Tab\"' only works on web")
                    .hasMessageContaining(mobile.key())
                    .hasMessageContaining("@web");
        }
    }
}
