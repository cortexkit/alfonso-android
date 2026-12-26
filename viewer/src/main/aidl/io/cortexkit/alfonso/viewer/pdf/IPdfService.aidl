package io.cortexkit.alfonso.viewer.pdf;

import android.os.ParcelFileDescriptor;
import android.os.SharedMemory;

/**
 * Everything that can be said between the app and the process that reads a PDF. Only numbers come back, and the colors
 * of points in a memory whose size the app has set. The app believes none of them: whoever has written the PDF may be
 * the one who answers.
 */
interface IPdfService {
    /**
     * Opens the one file of this process. Pictures will be drawn into the memory.
     * Returns how many pages it has, or one of the refusals in PdfService.
     */
    int open(in ParcelFileDescriptor file, in SharedMemory memory);

    /**
     * How large the pages from this one on are: width and height of each in points, as many pages as can be measured
     * in a short time, and at least one. A page that can't be read is 0 by 0.
     */
    int[] measure(int from);

    /**
     * Draws a part of a page into the memory, four bytes for each point and no gap between the lines. The page is
     * thought to be pageWidth points wide, and the part starts at left and top.
     * Returns false when the page can't be read.
     */
    boolean draw(int page, int pageWidth, int left, int top, int width, int height);
}
