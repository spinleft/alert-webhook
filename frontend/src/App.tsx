import { useEffect, useMemo, useState } from 'react';

type MonitorType = 'vacuum' | 'temperature' | 'flow';

type AlertRecord = {
  item_name: string;
  id: number;
  message: string;
  created_at: string;
  resolved: boolean;
};

type ItemSummary = {
  item_name: string;
  display_name: string;
  monitor_type: MonitorType;
  alert_enabled: boolean;
  currently_alerting: boolean;
  total_alerts: number;
};

type StatusResponse = {
  source_healthy: boolean;
  items: ItemSummary[];
};

const formatDate = (input: string) => new Date(input).toLocaleString();

const statusColor = (item: ItemSummary) => {
  if (!item.alert_enabled) return '#cfd2d9';
  if (item.currently_alerting) return '#ff6b6b';
  return '#34d399';
};

const fillColor = (item: ItemSummary) => {
  if (!item.alert_enabled) return '#f1f3f7';
  if (item.currently_alerting) return '#ffe5e9';
  return '#e7f7ef';
};

const textColor = (item: ItemSummary) => {
  if (!item.alert_enabled) return '#6b7287';
  if (item.currently_alerting) return '#b00020';
  return '#0f5132';
};

function App() {
  const [status, setStatus] = useState<StatusResponse | null>(null);

  const [expanded, setExpanded] = useState<Set<string>>(new Set());

  // per-item paged alerts
  const [alertsByItem, setAlertsByItem] = useState<Record<string, AlertRecord[]>>({});
  const [alertsPageByItem, setAlertsPageByItem] = useState<Record<string, number>>({});
  const [alertsTotalByItem, setAlertsTotalByItem] = useState<Record<string, number>>({});
  const [backendError, setBackendError] = useState(false);

  // global history (paged)
  const [history, setHistory] = useState<AlertRecord[]>([]);
  const [historyTotal, setHistoryTotal] = useState(0);
  const [historyOpen, setHistoryOpen] = useState(false);
  const [historyPage, setHistoryPage] = useState(0);

  const historyPageSize = 5;
  const itemPageSize = 5;

  const totalHistoryPages = useMemo(
    () => Math.max(1, Math.ceil(historyTotal / historyPageSize)),
    [historyTotal]
  );

  const icons: Record<MonitorType, string> = {
    vacuum: '🌀',
    temperature: '🌡️',
    flow: '💧'
  };

  const loadStatus = async () => {
    try {
      const res = await fetch('/api/status');
      if (!res.ok) throw new Error('status fetch failed');
      const json = (await res.json()) as StatusResponse;
      setStatus(json);
      setBackendError(false);
      return true;
    } catch (err) {
      setBackendError(true);
      return false;
    }
  };

  const loadHistory = async (page: number) => {
    const offset = page * historyPageSize;
    try {
      const res = await fetch(`/api/alerts/history?offset=${offset}&limit=${historyPageSize}`);
      if (!res.ok) throw new Error('history fetch failed');
      const json = (await res.json()) as { data: AlertRecord[]; total: number };
      setHistory(json.data);
      setHistoryTotal(json.total);
      setHistoryPage(page);
      setBackendError(false);
      return true;
    } catch (err) {
      setBackendError(true);
      return false;
    }
  };

  const loadAlerts = async (name: string, page: number) => {
    const offset = page * itemPageSize;
    try {
      const res = await fetch(
        `/api/items/${encodeURIComponent(name)}/alerts?offset=${offset}&limit=${itemPageSize}`
      );
      if (!res.ok) throw new Error('item alerts fetch failed');
      const json = (await res.json()) as { data: AlertRecord[]; total: number };
      setAlertsByItem((prev) => ({ ...prev, [name]: json.data }));
      setAlertsTotalByItem((prev) => ({ ...prev, [name]: json.total }));
      setAlertsPageByItem((prev) => ({ ...prev, [name]: page }));
      setBackendError(false);
      return true;
    } catch (err) {
      setBackendError(true);
      return false;
    }
  };

  useEffect(() => {
    const refreshAll = async () => {
      const expandedNames = Array.from(expanded);
      const alertFetches = expandedNames.map((name) =>
        loadAlerts(name, alertsPageByItem[name] ?? 0)
      );
      await Promise.all([loadStatus(), loadHistory(historyPage), ...alertFetches]);
    };

    refreshAll();
    const id = setInterval(refreshAll, 4000);
    return () => clearInterval(id);
  }, [historyPage, expanded, alertsPageByItem]);

  // 当 total 变化导致当前页越界时，自动回落到最后一页
  useEffect(() => {
    const lastPage = Math.max(0, totalHistoryPages - 1);
    if (historyPage > lastPage) {
      loadHistory(lastPage);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [totalHistoryPages]);

  const toggleExpand = (name: string) => {
    const next = new Set(expanded);
    if (next.has(name)) {
      next.delete(name);
      setExpanded(next);
      return;
    }
    next.add(name);
    setExpanded(next);

    // 展开时强制拉取（即使 stable 也可查到历史）
    const page = alertsPageByItem[name] ?? 0;
    loadAlerts(name, page);
  };

  const setItemEnabled = async (name: string, enabled: boolean) => {
    await fetch(`/api/items/${encodeURIComponent(name)}/${enabled ? 'activate' : 'inactivate'}`, {
      method: 'POST'
    });
    await loadStatus();
  };

  const setTypeEnabled = async (monitorType: MonitorType, enabled: boolean) => {
    await fetch(`/api/types/${monitorType}/${enabled ? 'activate' : 'inactivate'}`, {
      method: 'POST'
    });
    await loadStatus();
  };

  const resolveAlerts = async () => {
    try {
      const res = await fetch('/api/alerts/resolve', { method: 'POST' });
      if (!res.ok) {
        const json = (await res.json().catch(() => null)) as { error?: string } | null;
        const message = json?.error ?? 'Failed to resolve alert';
        window.alert(message);
        return;
      }
      await Promise.all([loadStatus(), loadHistory(historyPage)]);
      setBackendError(false);
    } catch (err) {
      setBackendError(true);
    }
  };

  const activeCount = useMemo(
    () => status?.items.filter((i) => i.currently_alerting).length ?? 0,
    [status]
  );

  const sortedItems = useMemo(() => {
    if (!status) return [] as ItemSummary[];
    return status.items
      .slice()
      .sort((a, b) => {
        // 先按是否告警：告警置顶
        if (a.currently_alerting !== b.currently_alerting) {
          return Number(b.currently_alerting) - Number(a.currently_alerting);
        }
        // 再按是否启用：启用置前、停用置底
        if (a.alert_enabled !== b.alert_enabled) {
          return Number(b.alert_enabled) - Number(a.alert_enabled);
        }
        return a.item_name.localeCompare(b.item_name);
      });
  }, [status]);

  const groupedByType = useMemo(() => {
    const groups: Record<MonitorType, ItemSummary[]> = { vacuum: [], temperature: [], flow: [] };
    sortedItems.forEach((item) => groups[item.monitor_type].push(item));
    return groups;
  }, [sortedItems]);

  const activeAlertItems = useMemo(
    () => sortedItems.filter((item) => item.currently_alerting),
    [sortedItems]
  );

  const latestHistory = history[0];

  return (
    <div className="page">
      <header className="hero minimal">
        <div className="pillars">
          <Badge
            tone={status?.source_healthy ? 'success' : 'danger'}
            label={status?.source_healthy ? 'Source healthy' : 'Source unreachable'}
          />
          <Badge tone={activeCount > 0 ? 'danger' : 'success'} label={`${activeCount} active alerts`} />
          <Badge tone="muted" label={`${status?.items.length ?? 0} items`} />
        </div>
        <button className="solid" onClick={resolveAlerts}>
          Resolve Alert
        </button>
        <button
          className="solid"
          onClick={() => {
            loadStatus();
            loadHistory(historyPage);
          }}
        >
          Refresh
        </button>
      </header>

      <main className="stack">
        {backendError && (
          <div className="item-card error-card">
            <div className="item-row" style={{ cursor: 'default' }}>
              <div className="item-main">
                <p className="item-title">Backend unavailable</p>
                <p className="item-sub">Server unreachable or crashed. Retrying…</p>
              </div>
            </div>
          </div>
        )}

        {/* Global History */}
        <section className="item-card history-card">
          <button className="history-head" onClick={() => setHistoryOpen((v) => !v)}>
            <span>History</span>
            <span className="item-arrow" aria-hidden>
              {historyOpen ? '▲' : '▼'}
            </span>
          </button>

          {history.length === 0 && <p className="muted empty-state">No alerts yet.</p>}

          {history.length > 0 && !historyOpen && (
            <div className="list">
              <div className="list-item">
                <div>
                  <p className="item-title">{latestHistory?.message}</p>
                  <p className="item-sub">
                    {latestHistory?.item_name} · {latestHistory ? formatDate(latestHistory.created_at) : ''}
                  </p>
                </div>
                {latestHistory && (
                  <Badge
                    tone={latestHistory.resolved ? 'muted' : 'danger'}
                    label={latestHistory.resolved ? 'Resolved' : 'Active'}
                  />
                )}
              </div>
            </div>
          )}

          {history.length > 0 && historyOpen && (
            <>
              <div className="list">
                {history.map((alert) => (
                  <div key={`${alert.item_name}-${alert.id}-${alert.created_at}`} className="list-item">
                    <div>
                      <p className="item-title">{alert.message}</p>
                      <p className="item-sub">
                        {alert.item_name} · {formatDate(alert.created_at)}
                      </p>
                    </div>
                    <Badge tone={alert.resolved ? 'muted' : 'danger'} label={alert.resolved ? 'Resolved' : 'Active'} />
                  </div>
                ))}
              </div>

              <div className="pager">
                <button className="link" disabled={historyPage === 0} onClick={() => loadHistory(Math.max(0, historyPage - 1))}>
                  Prev
                </button>
                <span className="pager-info">
                  Page {historyPage + 1} / {totalHistoryPages}
                </span>
                <button
                  className="link"
                  disabled={historyPage >= totalHistoryPages - 1}
                  onClick={() => loadHistory(historyPage + 1)}
                >
                  Next
                </button>
              </div>
            </>
          )}
        </section>

        {/* Pinned Active Alerts (不会从分组中消失，只是额外置顶副本) */}
        {activeAlertItems.length > 0 && (
          <section className="stack">
            <h3>Active alerts</h3>
            <div className="pinned-grid">
              {activeAlertItems.map((item) => {
                return (
                  <section
                    key={`${item.item_name}-pinned`}
                    className="item-card"
                    style={{
                      borderColor: statusColor(item),
                      background: '#ffe5e9',
                      color: '#b00020'
                    }}
                  >
                    <div className="item-row">
                      <div className="item-main">
                        <p className="item-title">
                          {icons[item.monitor_type]} {item.display_name}
                        </p>
                        <p className="item-sub">Active alert · {item.total_alerts} total</p>
                      </div>
                      <div className="item-meta" style={{ color: '#b00020' }}>
                        Active
                      </div>
                      <span className="item-arrow" aria-hidden>
                        !
                      </span>
                    </div>
                  </section>
                );
              })}
            </div>
          </section>
        )}

        {/* Groups */}
        {(['vacuum', 'temperature', 'flow'] as MonitorType[]).map((group) => {
          const items = groupedByType[group] || [];
          if (items.length === 0) return null;

          return (
            <section key={group} className="item-card">
              <div className="item-row">
                <div className="item-main">
                  <p className="item-title">{group.toUpperCase()}</p>
                  <p className="item-sub">{items.length} items</p>
                </div>

                <div className="item-meta" style={{ color: '#1d5bf0' }}>
                  <button className="link" onClick={() => setTypeEnabled(group, true)}>
                    Activate all
                  </button>
                  <button className="link" onClick={() => setTypeEnabled(group, false)}>
                    Inactivate all
                  </button>
                </div>
              </div>

              <div className="stack">
                {items.map((item) => {
                  const color = statusColor(item);
                  const alerts = alertsByItem[item.item_name] || [];
                  const expandedItem = expanded.has(item.item_name);
                  const arrow = expandedItem ? '▲' : '▼';

                  const alertsTotal = alertsTotalByItem[item.item_name] ?? alerts.length;
                  const itemPage = alertsPageByItem[item.item_name] ?? 0;
                  const itemTotalPages = Math.max(1, Math.ceil(alertsTotal / itemPageSize));

                  return (
                    <section
                      key={item.item_name}
                      className="item-card"
                      style={{
                        borderColor: color,
                        background: fillColor(item),
                        color: textColor(item),
                        opacity: item.alert_enabled ? 1 : 0.75
                      }}
                    >
                      <div className="item-row" onClick={() => toggleExpand(item.item_name)}>
                        <div className="item-main">
                          <p className="item-title">
                            {icons[item.monitor_type]} {item.display_name}
                          </p>
                          <p className="item-sub">
                            {item.alert_enabled ? 'Alerts enabled' : 'Alerts disabled'} · {item.total_alerts} total
                          </p>
                        </div>

                        <div className="item-meta" style={{ color }}>
                          {item.currently_alerting ? 'Active alert' : item.alert_enabled ? 'Stable' : 'Paused'}
                        </div>

                        <span className="item-arrow" aria-hidden>
                          {arrow}
                        </span>
                      </div>

                      <div className="actions" style={{ padding: '0 14px 10px' }}>
                        <button
                          className="link"
                          onClick={(e) => {
                            e.stopPropagation();
                            setItemEnabled(item.item_name, true);
                          }}
                        >
                          Activate
                        </button>
                        <button
                          className="link"
                          onClick={(e) => {
                            e.stopPropagation();
                            setItemEnabled(item.item_name, false);
                          }}
                        >
                          Inactivate
                        </button>
                      </div>

                      {expandedItem && (
                        <div className="item-body">
                          <div className="item-body-head">
                            <span>History</span>
                            <button
                              className="link"
                              onClick={(e) => {
                                e.stopPropagation();
                                loadAlerts(item.item_name, itemPage);
                              }}
                            >
                              Reload
                            </button>
                          </div>

                          {alerts.length === 0 && <p className="muted empty-state">No alerts yet.</p>}

                          <div className="list">
                            {alerts.map((a) => (
                              <div key={`${a.id}-${a.created_at}`} className="list-item">
                                <div>
                                  <p className="item-title">{a.message}</p>
                                  <p className="item-sub">{formatDate(a.created_at)}</p>
                                </div>
                                <Badge tone={a.resolved ? 'muted' : 'danger'} label={a.resolved ? 'Resolved' : 'Active'} />
                              </div>
                            ))}
                          </div>

                          <div className="pager">
                            <button
                              className="link"
                              disabled={itemPage === 0}
                              onClick={(e) => {
                                e.stopPropagation();
                                loadAlerts(item.item_name, Math.max(0, itemPage - 1));
                              }}
                            >
                              Prev
                            </button>
                            <span className="pager-info">
                              Page {itemPage + 1} / {itemTotalPages}
                            </span>
                            <button
                              className="link"
                              disabled={itemPage >= itemTotalPages - 1}
                              onClick={(e) => {
                                e.stopPropagation();
                                loadAlerts(item.item_name, itemPage + 1);
                              }}
                            >
                              Next
                            </button>
                          </div>
                        </div>
                      )}
                    </section>
                  );
                })}
              </div>
            </section>
          );
        })}
      </main>
    </div>
  );
}

const Badge = ({ tone, label }: { tone: 'success' | 'danger' | 'muted'; label: string }) => {
  const palette = {
    success: '#1ec28b',
    danger: '#ff5c8d',
    muted: '#a7b0c0'
  } as const;

  return (
    <span
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        gap: 8,
        padding: '6px 12px',
        borderRadius: 999,
        fontSize: 13,
        fontWeight: 600,
        letterSpacing: 0.4,
        color: '#0d1321',
        background: '#f8f9fb',
        border: `1px solid ${palette[tone]}`
      }}
    >
      <span
        style={{
          width: 10,
          height: 10,
          borderRadius: '50%',
          background: palette[tone]
        }}
      />
      {label}
    </span>
  );
};

export default App;
