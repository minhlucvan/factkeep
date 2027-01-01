package dev.factkeep.mobile.mvp.web

import org.junit.Assert.assertEquals
import org.junit.Test

/** Round 27: system font scale -> WebView textZoom percent. */
class WebTextZoomTest {
    @Test
    fun theDefaultAndTwoHundredPercentMapDirectly() {
        assertEquals(100, WebTextZoom.zoomFor(1.0f))
        assertEquals(200, WebTextZoom.zoomFor(2.0f))
    }

    @Test
    fun intermediateScalesRoundToWholePercents() {
        assertEquals(130, WebTextZoom.zoomFor(1.3f))
        assertEquals(115, WebTextZoom.zoomFor(1.15f))
        assertEquals(85, WebTextZoom.zoomFor(0.85f))
    }

    @Test
    fun theZoomIsClampedToFiftyThroughTwoHundred() {
        assertEquals(200, WebTextZoom.zoomFor(2.5f))
        assertEquals(200, WebTextZoom.zoomFor(4.0f))
        assertEquals(50, WebTextZoom.zoomFor(0.5f))
        assertEquals(50, WebTextZoom.zoomFor(0.1f))
    }

    @Test
    fun oddValuesFallBackToTheDefault() {
        assertEquals(100, WebTextZoom.zoomFor(Float.NaN))
        assertEquals(100, WebTextZoom.zoomFor(0f))
        assertEquals(100, WebTextZoom.zoomFor(-1f))
    }
}
