.PHONY: try csql docker-down

# The disposable database of scripts/cubrid-up.sh. CUBRID_TEST_PORT chooses the port.
CUBRID_TEST_PORT ?= 33000
COOKBOOK_PORT ?= $(CUBRID_TEST_PORT)
COOKBOOK_CONTAINER ?= cubrid-cookbook
COOKBOOK_DB ?= cookbook
COOKBOOK_USER ?= cookbook
COOKBOOK_PASSWORD ?= cookbook-local-only
export COOKBOOK_PORT COOKBOOK_CONTAINER COOKBOOK_DB COOKBOOK_USER COOKBOOK_PASSWORD
CSQL_ARGS = csql -u "$$COOKBOOK_USER" -p "$$COOKBOOK_PASSWORD" "$$COOKBOOK_DB"
CSQL = docker exec "$$COOKBOOK_CONTAINER" $(CSQL_ARGS)
# $(value) passes SQL on as typed; otherwise Make would expand a "$" in the statement.
export LAB_SQL = $(value SQL)

# Only a container that cubrid-up.sh created is started again; for any other one of the
# same name, cubrid-up.sh stops with an explanation.
try: ## Start CUBRID in Docker, wait until it answers and run a first query
	@if [ "$$(docker container inspect -f '{{index .Config.Labels "cookbook.managed"}}' "$$COOKBOOK_CONTAINER" 2>/dev/null)" = true ]; then \
		docker start "$$COOKBOOK_CONTAINER" >/dev/null; \
	else scripts/cubrid-up.sh; fi
	@scripts/cubrid-wait.sh
	@$(CSQL) -c "SELECT VERSION()"

csql: ## Open CUBRID's own SQL shell, or run one statement with SQL="..."
ifdef SQL
	@$(CSQL) -c "$$LAB_SQL"
else
	@docker exec -it "$$COOKBOOK_CONTAINER" $(CSQL_ARGS)
endif

docker-down: ## Stop CUBRID and keep the data (scripts/cubrid-down.sh deletes it)
	docker stop "$$COOKBOOK_CONTAINER"
