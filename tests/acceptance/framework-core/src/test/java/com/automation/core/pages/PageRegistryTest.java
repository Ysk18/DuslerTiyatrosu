package com.automation.core.pages;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.config.Platform;
import com.automation.core.pages.sample.home.HomePage;
import com.automation.core.pages.sample.login.LoginPage;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;

class PageRegistryTest {

    private static final String SAMPLE = "com.automation.core.pages.sample.login, com.automation.core.pages.sample.home";

    @AfterEach
    void clear() {
        CurrentPage.clear();
    }

    @Test
    void findsPagesInSubPackagesAndSkipsNonPages() {
        PageRegistry registry = PageRegistry.forPackages(SAMPLE);

        assertThat(registry.pages()).extracting(PageDefinition::name).containsExactly("Home", "LoginPage");
    }

    @Test
    void wholeTreeCanBeScannedFromParentPackage() {
        assertThatThrownBy(() -> PageRegistry.forPackages("com.automation.core.pages.sample"))
                .isInstanceOf(PageException.class)
                .hasMessageContaining("Two page classes are named 'Same'");
    }

    @Test
    void readsLocatorsInheritedElementsAndAnchor() {
        PageDefinition login = PageRegistry.forPackages(SAMPLE).page("LoginPage");

        assertThat(login.type()).isEqualTo(LoginPage.class);
        assertThat(login.elements().keySet())
                .containsExactly("BACK_BUTTON", "USERNAME_FIELD", "PASSWORD_FIELD", "LOGIN_BUTTON");
        assertThat(login.anchor()).contains("USERNAME_FIELD");
    }

    @Test
    void pageNameLookupIsForgivingAboutCase() {
        assertThat(PageRegistry.forPackages(SAMPLE).page("home").type()).isEqualTo(HomePage.class);
    }

    @Test
    void unknownPageListsAvailablePages() {
        assertThatThrownBy(() -> PageRegistry.forPackages(SAMPLE).page("Settings"))
                .isInstanceOf(PageException.class)
                .hasMessageContaining("Home, LoginPage");
    }

    @Test
    void elementOnCurrentPage() {
        CurrentPage.set(PageRegistry.forPackages(SAMPLE).page("LoginPage"));

        ElementRef ref = ElementRef.of(CurrentPage.require(), "USERNAME_FIELD");

        assertThat(ref.label()).isEqualTo("LoginPage.USERNAME_FIELD");
        assertThat(ref.by(Platform.ANDROID)).hasToString("AppiumBy.accessibilityId: username");
    }

    @Test
    void unknownElementListsElementsAndHowToSwitchPage() {
        PageDefinition login = PageRegistry.forPackages(SAMPLE).page("LoginPage");

        assertThatThrownBy(() -> ElementRef.of(login, "WELCOME_TEXT"))
                .isInstanceOf(PageException.class)
                .hasMessageContaining("USERNAME_FIELD")
                .hasMessageContaining("I use \"<Page>\" page");
    }

    @Test
    void emptyLocatorExplainsWhereToFillIt() {
        ElementRef ref = ElementRef.of(PageRegistry.forPackages(SAMPLE).page("LoginPage"), "LOGIN_BUTTON");

        assertThatThrownBy(() -> ref.by(Platform.ANDROID))
                .isInstanceOf(PageException.class)
                .hasMessageContaining("LoginPage.LOGIN_BUTTON has no locator value yet")
                .hasMessageContaining(LoginPage.class.getName());
    }

    @Test
    void noCurrentPageExplainsWhichStepIsMissing() {
        assertThatThrownBy(CurrentPage::require).hasMessageContaining("I use \"LoginPage\" page");
    }
}
