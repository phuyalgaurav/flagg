from .provision_promo_staff import Command as PromoStaffCommand


class Command(PromoStaffCommand):
    help = "Create a staff login for the Flagg operations dashboard."

    permissions = (
        *PromoStaffCommand.permissions,
        "view_account", "view_paymentevent", "view_routingdevice",
        "view_matchdestination", "view_matchdestinationcapture", "view_matchdestinationreview",
    )
    success_message = "Created an operations staff account."
