#!/bin/bash

# MAke sure script is executable
# Script to call updateStats API endpoint
# Log file location (same directory as script)
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
LOG_FILE="$SCRIPT_DIR/update_stats.log"

# API endpoint
API_URL="http://localhost:3000/projects/internal/actions/updateStats"

# Timestamp for logging
TIMESTAMP=$(date '+%Y-%m-%d %H:%M:%S')

# Make the API call
echo "[$TIMESTAMP] Calling updateStats API..." >> "$LOG_FILE"

RESPONSE=$(curl -s -w "\n%{http_code}" -X POST "$API_URL")
HTTP_CODE=$(echo "$RESPONSE" | tail -n1)
BODY=$(echo "$RESPONSE" | sed '$d')

if [ "$HTTP_CODE" -eq 200 ]; then
    echo "[$TIMESTAMP] Success: HTTP $HTTP_CODE" >> "$LOG_FILE"
    echo "[$TIMESTAMP] Response: $BODY" >> "$LOG_FILE"
else
    echo "[$TIMESTAMP] Error: HTTP $HTTP_CODE" >> "$LOG_FILE"
    echo "[$TIMESTAMP] Response: $BODY" >> "$LOG_FILE"
fi

echo "[$TIMESTAMP] Completed" >> "$LOG_FILE"
echo "---" >> "$LOG_FILE"