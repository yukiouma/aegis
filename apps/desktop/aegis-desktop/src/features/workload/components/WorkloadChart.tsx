import { useMemo } from "react";
import {
  BarPlot,
  ChartsDataProvider,
  ChartsLegend,
  ChartsSurface,
  ChartsText,
  ChartsTooltip,
  ChartsXAxis,
  ChartsYAxis,
  ScatterPlot,
  type BarSeriesType,
  type ChartsTextProps,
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

  // The people on the axis. The band's value is the person's code:
  // the database makes the code unique, and a band axis would
  // collapse two people who share a name into one row.
  const codes = useMemo(() => rows.map((row) => row.userCode), [rows]);
  const names = useMemo(
    () => new Map(rows.map((row) => [row.userCode, row.userName] as const)),
    [rows],
  );

  // The tick renders the person's name, falling back to the code when
  // there is no name to render.
  const TickLabel = useMemo(() => {
    const Component = ({ text, ...rest }: ChartsTextProps) => (
      <ChartsText {...rest} text={names.get(text) || text} />
    );
    return Component;
  }, [names]);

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
    // mission workload is on the same axis to be compared with. A
    // person who leads no project gets no dot: a dot at zero would
    // sit on the axis and read as a mark.
    if (showMission && showLeader) {
      list.push({
        type: "scatter",
        id: "leader-dot",
        xAxisId: X_AXIS_ID,
        yAxisId: Y_AXIS_ID,
        // The library types a scatter point's `y` as a number, but its
        // position mapping handles ordinal scales and the band value
        // is the person's code.
        data: rows
          .filter((row) => row.leaderWorkload > 0)
          .map((row) => ({
            x: row.leaderWorkload,
            y: row.userCode,
          })) as unknown as ScatterSeriesType["data"],
        label: t("workload.series.leader"),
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
      yAxis={[{ id: Y_AXIS_ID, scaleType: "band", data: codes }]}
    >
      <ChartsSurface>
        <BarPlot />
        {showMission && showLeader ? <ScatterPlot /> : null}
        <ChartsXAxis axisId={X_AXIS_ID} />
        <ChartsYAxis axisId={Y_AXIS_ID} slots={{ axisTickLabel: TickLabel }} />
      </ChartsSurface>
      <ChartsLegend />
      {/* The tooltip is per mark, so it names the kind of workload the
          mark stands for and the count it carries. */}
      <ChartsTooltip trigger="item" />
    </ChartsDataProvider>
  );
}
