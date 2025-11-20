import {
    isAdmin
} from '../../utils/util.js'

Page({
    data: {

    },

    goUrl(e) {
        const url = e.currentTarget.dataset.url
        wx.navigateTo({
            url,
        })

    },

    async goAdmin() {
        const canEnter = await isAdmin()
        if (canEnter) {
            wx.navigateTo({
                url: '/admin/index',
            })
        }
    }

})