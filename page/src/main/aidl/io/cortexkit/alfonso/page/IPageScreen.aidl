package io.cortexkit.alfonso.page;

/** What the app can say to the process that shows a page. */
oneway interface IPageScreen {
    /** A PageState, as PageState.kt writes it. */
    void show(in Bundle state);

    /** A finished sentence about the page while it stays as it is, or null when there's none any more. */
    void says(@nullable String sentence);

    /** Another screen shows the opening now. This one goes, and the page isn't closed. */
    void replaced();

    void close();
}
