package app.astral.android

import android.app.Activity
import android.graphics.Rect
import android.os.Build
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import org.json.JSONArray
import org.json.JSONObject

object ScreenGeometry {
    private const val MAX_VISITED = 4096

    fun screen(activity: Activity): String {
        val decor = activity.window.decorView
        val density = activity.resources.displayMetrics.density
        val insets = decor.rootWindowInsets?.let(::edges) ?: Rect()
        return JSONObject()
            .put("width", decor.width / density)
            .put("height", decor.height / density)
            .put(
                "insets",
                JSONObject()
                    .put("top", insets.top / density)
                    .put("left", insets.left / density)
                    .put("bottom", insets.bottom / density)
                    .put("right", insets.right / density),
            )
            .put("regions", frames(regions(decor), density))
            .toString()
    }

    fun covered(activity: Activity, reach: Long): String {
        val decor = activity.window.decorView
        val density = activity.resources.displayMetrics.density
        val regions = regions(decor)
        val margin = (reach * density).toInt()
        val near = regions.map {
            Rect(it).apply {
                inset(-margin, -margin)
                intersect(0, 0, decor.width, decor.height)
            }
        }
        val views = JSONArray()
        if (regions.isNotEmpty()) collect(decor, near, density, views)
        return JSONObject().put("regions", frames(regions, density)).put("views", views).toString()
    }

    private fun edges(insets: WindowInsets): Rect {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val edges = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            return Rect(edges.left, edges.top, edges.right, edges.bottom)
        }
        @Suppress("DEPRECATION")
        return Rect(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
    }

    private fun regions(decor: View): List<Rect> = decor.rootWindowInsets?.displayCutout?.boundingRects.orEmpty()

    private fun frame(bounds: Rect, density: Float): JSONObject = JSONObject()
        .put("x", bounds.left / density)
        .put("y", bounds.top / density)
        .put("width", bounds.width() / density)
        .put("height", bounds.height() / density)

    private fun frames(rects: List<Rect>, density: Float) = JSONArray(rects.map { frame(it, density) })

    private data class Pending(val view: View, val parent: Int, val scrolling: Boolean, val scrolled: Boolean)

    private fun scrolls(view: View) = view.isScrollContainer ||
        view.canScrollVertically(1) || view.canScrollVertically(-1) ||
        view.canScrollHorizontally(1) || view.canScrollHorizontally(-1)

    private fun awayFromTop(view: View) =
        view.canScrollVertically(if (view.scaleY < 0f) 1 else -1) || view.canScrollHorizontally(-1)

    private fun collect(root: View, regions: List<Rect>, density: Float, found: JSONArray) {
        val pending = ArrayDeque<Pending>().apply { add(Pending(root, -1, false, false)) }
        val location = IntArray(2)
        var visited = 0
        while (pending.isNotEmpty() && visited < MAX_VISITED) {
            val (view, parent, scrolling, scrolled) = pending.removeLast()
            visited++
            if (!view.isShown || view.alpha <= 0f) continue
            view.getLocationInWindow(location)
            val bounds = Rect(location[0], location[1], location[0] + view.width, location[1] + view.height)
            if (regions.none { Rect.intersects(it, bounds) }) continue
            val identifier = runCatching { view.createAccessibilityNodeInfo().viewIdResourceName }.getOrNull()
            var ancestor = parent
            if (identifier != null && ":id/" !in identifier) {
                ancestor = found.length()
                found.put(
                    JSONObject()
                        .put("id", identifier)
                        .put("label", "")
                        .put("frame", frame(bounds, density))
                        .put("parent", parent)
                        .put("pressable", view.isClickable)
                        .put("scrolls", scrolling)
                        .put("scrolled", scrolled),
                )
            }
            val group = view as? ViewGroup ?: continue
            val inner = scrolling || scrolls(group)
            val away = scrolled || awayFromTop(group)
            for (index in group.childCount - 1 downTo 0) pending.addLast(Pending(group.getChildAt(index), ancestor, inner, away))
        }
    }
}
