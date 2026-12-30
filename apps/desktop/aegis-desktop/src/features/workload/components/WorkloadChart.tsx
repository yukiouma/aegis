import { useMemo } from "react";
import {
  BarPlot,
  ChartsDataProvider,
  ChartsLegend,
  ChartsSurface,
  ChartsTooltip,
  ChartsXAxis,
  ChartsYAxis,
  ScatterPlot,
  type BarSeriesType,
  type ScatterSeriesType,
} from "@aegis/ui/charts";
import { useI18n } from "@aegis/ui/i18n";

import type { UserWorkload } from "../../../shared/api";

/** The x axis: the count of units. */
const X_AXIS_ID = "x";
/** The y axis: the people. */
const Y_AXIS_ID = "y";

/** The chart's drawing area, in px. */
const CHART_WIDTH = 760;
const CHART_HEIGHT = 420;

export interface WorkloadChartProps {
  /** The people, already ordered for display — heaviest first. */
  rows: UserWorkload[];
  /** Whether the mission workload is drawn. */
  showMission: boolean;
  /** Whether the leader workload is drawn. */
  showLeader: boolean;
}

/**
 * The workload of every user, as one graph.
 *
 * The bars are the mission workload and the dots are the leader
 * workload, drawn over one axis of people and one scale of units — so
 * a reader compares the two kinds for one person without translating
 * between them. With one kind on its own, the graph is a plain bar
 * chart of that kind.
 *
 * The graph is drawn from the chart library's composition primitives
 * rather than from its `BarChart` / `ScatterChart`, because neither of
 * those holds the other's series and this graph holds both.
 */
export function WorkloadChart({ rows, showMission, showLeader }: WorkloadChartProps) {
  const { t } = useI18n();

  // The people on the axis. The band's value is the person's code: the
  // database makes the code unique, and a band axis would collapse two
  // people who share a name into one row.
  const names = useMemo(
    () => new Map(rows.map((row) => [row.userCode, row.userName] as const)),
    [rows],
  );
  // The codes are the map's keys, in the order of the rows — the
  // database makes the code unique, so there is one key per row.
  const codes = useMemo(() => Array.from(names.keys()), [names]);

  // The name a person is shown by. The axis resolves it from the
  // band's *value*, not from the label it draws: the library shortens a
  // label that does not fit, and a shortened code would not be found
  // in the map — the row would fall back to showing the code among the
  // names. A person with no name is shown by their code, which is the
  // only thing that identifies them.
  const displayNameFor = (code: string) => names.get(code) || code;

  const series = useMemo(() => {
    const list: (BarSeriesType | ScatterSeriesType)[] = [
      {
        type: "bar",
        id: showMission ? "mission" : "leader",
        xAxisId: X_AXIS_ID,
        yAxisId: Y_AXIS_ID,
        layout: "horizontal",
        data: rows.map((row) =>
          showMission ? row.missionWorkload : row.leaderWorkload,
        ),
        label: showMission
          ? t("workload.series.mission")
          : t("workload.series.leader"),
      },
    ];

    // The dot stands for the leader workload, and only when the
    // mission workload is on the same axis to be compared with.
    //
    // There is one point per row, in the order of the rows: the
    // tooltip reads a row's value by the row's index, so the points
    // have to line up with the rows. A person who leads no project
    // gets a point at zero, which says so.
    if (showMission && showLeader) {
      list.push({
        type: "scatter",
        id: "leader-dot",
        xAxisId: X_AXIS_ID,
        yAxisId: Y_AXIS_ID,
        // The library types a scatter point's `y` as a number, but its
        // position mapping handles ordinal scales and the band value
        // is the person's code.
        data: rows.map((row) => ({
          x: row.leaderWorkload,
          y: row.userCode,
        })) as unknown as ScatterSeriesType["data"],
        label: t("workload.series.leader"),
        // The library's own formatter for a point reads it as a pair
        // and writes "(1, u1)" — the count and the code of the row. The
        // tooltip says what the dot carries, which is the count.
        valueFormatter: (value) => String(value.x),
      });
    }

    return list;
  }, [rows, showMission, showLeader, t]);

  return (
    <ChartsDataProvider
      width={CHART_WIDTH}
      height={CHART_HEIGHT}
      series={series}
      xAxis={[
        {
          id: X_AXIS_ID,
          scaleType: "linear",
          // The axis counts units, so the ticks are whole numbers: a
          // reader is counting forms and projects, not reading
          // fractions.
          tickLabelInterval: (value: number) =>
            Math.abs(value - Math.round(value)) < 1e-6,
          valueFormatter: (value: number) => `${Math.round(value)}`,
        },
      ]}
      yAxis={[
        {
          id: Y_AXIS_ID,
          scaleType: "band",
          data: codes,
          // The axis is as wide as the widest name it has to draw. Left
          // to its default width the library shortens any label that
          // does not fit, and a name that came out shortened was not
          // the name at all.
          width: "auto",
          // The axis renders the person's name, and so does the
          // tooltip, which reads the row the pointer is over.
          valueFormatter: (value: string) => displayNameFor(value),
        },
      ]}
    >
      <ChartsSurface>
        <BarPlot />
        {showMission && showLeader ? <ScatterPlot /> : null}
        <ChartsXAxis axisId={X_AXIS_ID} />
        <ChartsYAxis axisId={Y_AXIS_ID} />
      </ChartsSurface>
      <ChartsLegend />
      {/* The tooltip is per axis: it describes the row the pointer is
          over — the person, and each kind of workload they carry. The
          library cannot describe a mark (its closest-point search
          indexes scatter series only), and a mark's tooltip would have
          to be the mark's own value. */}
      <ChartsTooltip trigger="axis" />
    </ChartsDataProvider>
  );
}
