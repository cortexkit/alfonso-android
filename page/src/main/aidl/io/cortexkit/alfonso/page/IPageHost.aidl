package io.cortexkit.alfonso.page;

import io.cortexkit.alfonso.page.IPageScreen;

/**
 * What the process that shows a page can say to the app. It knows its opening only by a number. After the page was
 * closed, the number means nothing any more, and every call with it does nothing.
 *
 * An opening can go over to a second screen, in another process. "nth" is the number of the one that speaks, and what an earlier one says late
 * does nothing. Only a person's "close" counts from every screen.
 */
interface IPageHost {
    /** The screen is there and wants to know what to show. False: nobody knows this opening, and the screen has to go. */
    boolean attach(long opening, int nth, IPageScreen screen);

    /** Whether the person sees it. */
    oneway void visible(long opening, int nth, boolean visible);

    /** The person has tapped something that the app does. The number is one of PageWish. */
    oneway void wish(long opening, int nth, int wish);

    /** The screen goes, and its process with it. */
    oneway void closed(long opening);
}
