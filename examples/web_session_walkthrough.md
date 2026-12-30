# Example Agent Workflow

1. `connect_session` (`{"platform": "web", "target": "https://example.com"}`)
2. `get_ui_tree` (`{"sessionId": "<id>"}`)
3. `find_elements` (`{"sessionId": "<id>", "role": "button"}`)
4. `highlight_element` (`{"sessionId": "<id>", "elementId": "web_12"}`)
5. `click_element` (`{"sessionId": "<id>", "elementId": "web_12"}`)
6. `get_recent_events` (`{"sessionId": "<id>", "limit": 10}`)
