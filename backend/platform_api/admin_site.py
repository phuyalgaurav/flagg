from django.contrib.admin import AdminSite
from django.contrib.admin.apps import AdminConfig


class FlaggAdminSite(AdminSite):
    site_header = "Flagg Operations"
    site_title = "Flagg Operations"
    index_title = "Overview"
    site_url = None

    navigation = {
        "Players": {"account": "Users", "routingdevice": "Devices"},
        "Game routing": {
            "matchdestination": "Game IPs",
            "matchdestinationcapture": "Captures",
            "matchdestinationreview": "Destination reviews",
        },
    }

    def each_context(self, request):
        context = super().each_context(request)
        platform_models = {}
        other_sections = []
        for app in context["available_apps"]:
            if app["app_label"] == "platform_api":
                platform_models = {model["object_name"].lower(): model for model in app["models"]}
            else:
                other_sections.append((app["name"], app["models"]))

        sections = [
            (label, [
                {**platform_models[key], "name": name}
                for key, name in models.items() if key in platform_models
            ])
            for label, models in self.navigation.items()
        ]
        return {**context, "operations_sections": [
            (label, models) for label, models in [*sections, *other_sections] if models
        ]}


class FlaggAdminConfig(AdminConfig):
    default_site = "platform_api.admin_site.FlaggAdminSite"
