package com.automation.projects.template.steps;

import com.automation.core.actions.ElementActions;
import com.automation.core.data.TestData;
import com.automation.core.pages.CurrentPage;
import com.automation.core.pages.ElementRef;
import com.automation.core.pages.PageRegistry;
import io.cucumber.java.en.When;

/**
 * Steps that only this project needs. The generic steps (I use / I tap on / I send / I verify)
 * come from the framework; add a class like this only for shortcuts or app-specific logic.
 * Delete it if you do not need it.
 */
public class ProjectSteps {

    /** Example shortcut: {@code When I log in with "${valid.username}" and "${valid.password}"}. */
    @When("I log in with {string} and {string}")
    public void iLogInWith(String username, String password) {
        CurrentPage.set(PageRegistry.current().page("LoginPage"));
        ElementActions.type(ElementRef.resolve("USERNAME_FIELD"), TestData.resolve(username));
        ElementActions.type(ElementRef.resolve("PASSWORD_FIELD"), TestData.resolve(password));
        ElementActions.tap(ElementRef.resolve("LOGIN_BUTTON"));
    }
}
